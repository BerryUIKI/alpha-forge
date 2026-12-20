// Tests for PerformanceService.
//
// Covers compute_summary (insufficient data, single point, two points, account
// not found) and get_time_series. Valuation rows are seeded directly through
// ValuationRepository with zero net contribution so the performance math is
// deterministic (return is then purely the change in total value).

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use rust_decimal::Decimal;
    use std::sync::Arc;

    use crate::database::repositories::account_repository::AccountRepository;
    use crate::database::repositories::test_support::setup_test_db;
    use crate::database::repositories::valuation_repository::ValuationRepository;
    use crate::error::AppError;
    use crate::services::performance_service::PerformanceService;
    use domain::financial::{
        AccountType, BasisStatus, CreateAccountInput, ExternalFlowSource, TrackingMode,
        UpsertValuationInput, ValuationStatus,
    };

    fn dec(value: &str) -> Decimal {
        Decimal::from_str_exact(value).expect("valid decimal")
    }

    fn create_performance_service(pool: &sqlx::SqlitePool) -> PerformanceService {
        let valuation_repo = Arc::new(ValuationRepository::new(pool.clone()));
        let account_repo = Arc::new(AccountRepository::new(pool.clone()));
        PerformanceService::new(valuation_repo, account_repo)
    }

    async fn create_account(pool: &sqlx::SqlitePool, name: &str) -> String {
        let repo = AccountRepository::new(pool.clone());
        let account = repo
            .create(CreateAccountInput {
                workspace_id: None,
                name: name.to_string(),
                account_type: AccountType::Securities,
                group_name: None,
                currency: "USD".to_string(),
                is_default: false,
                platform_id: None,
                account_number: None,
                tracking_mode: TrackingMode::Transactions,
            })
            .await
            .expect("Failed to create account");
        account.id
    }

    async fn upsert_valuation(
        pool: &sqlx::SqlitePool,
        account_id: &str,
        date: NaiveDate,
        total_value: &str,
    ) {
        let valuation_repo = Arc::new(ValuationRepository::new(pool.clone()));
        valuation_repo
            .upsert(UpsertValuationInput {
                account_id: account_id.to_string(),
                valuation_date: date,
                account_currency: "USD".to_string(),
                base_currency: "USD".to_string(),
                fx_rate_to_base: dec("1"),
                cash_balance: dec("0"),
                investment_market_value: dec(total_value),
                total_value: dec(total_value),
                cost_basis: dec("9500"),
                net_contribution: dec("0"),
                cash_balance_base: dec("0"),
                investment_market_value_base: dec(total_value),
                total_value_base: dec(total_value),
                cost_basis_base: dec("9500"),
                net_contribution_base: dec("0"),
                external_inflow_base: Decimal::ZERO,
                external_outflow_base: Decimal::ZERO,
                performance_eligible_value_base: dec(total_value),
                external_flow_source: ExternalFlowSource::NoFlow,
                value_status: ValuationStatus::Complete,
                basis_status: BasisStatus::Complete,
            })
            .await
            .expect("Failed to upsert valuation");
    }

    // ── Tests ───────────────────────────────────────────────────────────────────

    #[tokio::test]
    async fn test_compute_summary_insufficient_data() {
        let pool = setup_test_db().await;
        let account_id = create_account(&pool, "No Data").await;
        let service = create_performance_service(&pool);

        let aug13 = NaiveDate::from_ymd_opt(2026, 8, 13).expect("valid date");
        let aug14 = NaiveDate::from_ymd_opt(2026, 8, 14).expect("valid date");

        let summary = service
            .compute_summary(&account_id, aug13, aug14)
            .await
            .expect("compute_summary should succeed");

        assert_eq!(summary.data_quality, "insufficient_data");
        assert_eq!(summary.total_return_pct, None);
        assert_eq!(summary.xirr_pct, None);
        assert_eq!(summary.twr_pct, None);
        assert_eq!(summary.start_value, Decimal::ZERO);
        assert_eq!(summary.end_value, Decimal::ZERO);
    }

    #[tokio::test]
    async fn test_compute_summary_single_point() {
        let pool = setup_test_db().await;
        let account_id = create_account(&pool, "Single Point").await;
        let aug13 = NaiveDate::from_ymd_opt(2026, 8, 13).expect("valid date");
        upsert_valuation(&pool, &account_id, aug13, "10000").await;

        let service = create_performance_service(&pool);
        let summary = service
            .compute_summary(&account_id, aug13, aug13)
            .await
            .expect("compute_summary should succeed");

        assert_eq!(summary.data_quality, "insufficient_data");
        assert_eq!(summary.total_return_pct, None);
        assert_eq!(summary.start_value, dec("10000"));
        assert_eq!(summary.end_value, dec("10000"));
    }

    #[tokio::test]
    async fn test_compute_summary_with_two_points() {
        let pool = setup_test_db().await;
        let account_id = create_account(&pool, "Two Points").await;
        let aug13 = NaiveDate::from_ymd_opt(2026, 8, 13).expect("valid date");
        let aug14 = NaiveDate::from_ymd_opt(2026, 8, 14).expect("valid date");

        // No net contributions: return reflects only the change in total value
        upsert_valuation(&pool, &account_id, aug13, "10000").await;
        upsert_valuation(&pool, &account_id, aug14, "10500").await;

        let service = create_performance_service(&pool);
        let summary = service
            .compute_summary(&account_id, aug13, aug14)
            .await
            .expect("compute_summary should succeed");

        // Opening capital is the initial cash flow even without new deposits.
        assert!(summary.xirr_pct.is_some());
        assert_eq!(summary.data_quality, "complete");
        assert_eq!(summary.start_value, dec("10000"));
        assert_eq!(summary.end_value, dec("10500"));
        assert_eq!(summary.net_contribution, Decimal::ZERO);
        assert_eq!(summary.total_return_pct, Some(dec("5"))); // (10500 - 10000) / 10000
        assert_eq!(summary.twr_pct, Some(dec("5")));
        assert_eq!(summary.total_gain, dec("500"));
    }

    #[tokio::test]
    async fn test_get_time_series() {
        let pool = setup_test_db().await;
        let account_id = create_account(&pool, "Time Series").await;
        let aug13 = NaiveDate::from_ymd_opt(2026, 8, 13).expect("valid date");
        let aug14 = NaiveDate::from_ymd_opt(2026, 8, 14).expect("valid date");
        let aug15 = NaiveDate::from_ymd_opt(2026, 8, 15).expect("valid date");

        upsert_valuation(&pool, &account_id, aug13, "10000").await;
        upsert_valuation(&pool, &account_id, aug14, "10500").await;
        upsert_valuation(&pool, &account_id, aug15, "11000").await;

        let service = create_performance_service(&pool);
        let points = service
            .get_time_series(&account_id)
            .await
            .expect("get_time_series should succeed");

        assert_eq!(points.len(), 3);

        // First point has no previous value, so no daily return
        assert_eq!(points[0].date, aug13);
        assert_eq!(points[0].total_value, dec("10000"));
        assert_eq!(points[0].daily_return_pct, None);
        assert_eq!(points[0].cumulative_return_pct, Some(Decimal::ZERO));

        assert_eq!(points[1].date, aug14);
        assert_eq!(points[1].total_value, dec("10500"));
        assert_eq!(points[1].daily_return_pct, Some(dec("5")));
        assert_eq!(points[1].cumulative_return_pct, Some(dec("5")));

        assert_eq!(points[2].date, aug15);
        assert_eq!(points[2].total_value, dec("11000"));
        assert_eq!(points[2].cumulative_return_pct, Some(dec("10")));
    }

    #[tokio::test]
    async fn test_compute_summary_account_not_found() {
        let pool = setup_test_db().await;
        let service = create_performance_service(&pool);

        let aug13 = NaiveDate::from_ymd_opt(2026, 8, 13).expect("valid date");
        let aug14 = NaiveDate::from_ymd_opt(2026, 8, 14).expect("valid date");

        let result = service
            .compute_summary("non-existent-id", aug13, aug14)
            .await;

        assert!(result.is_err());
        match result.unwrap_err() {
            AppError::NotFound(msg) => assert!(msg.contains("not found")),
            _ => panic!("Expected NotFound error"),
        }
    }

    #[tokio::test]
    async fn test_compute_consolidated_treats_late_account_as_inflow() {
        let pool = setup_test_db().await;
        let account_a = create_account(&pool, "Account A").await;
        let account_b = create_account(&pool, "Account B").await;

        let aug12 = NaiveDate::from_ymd_opt(2026, 8, 12).expect("valid date");
        let aug13 = NaiveDate::from_ymd_opt(2026, 8, 13).expect("valid date");
        let aug15 = NaiveDate::from_ymd_opt(2026, 8, 15).expect("valid date");

        // Account A is funded before the measured period and grows 10%.
        upsert_valuation(&pool, &account_a, aug12, "10000").await;
        upsert_valuation(&pool, &account_a, aug13, "10000").await;
        upsert_valuation(&pool, &account_a, aug15, "11000").await;

        // Account B first appears mid-period with 5,000: this is an external
        // inflow, not investment return.
        upsert_valuation(&pool, &account_b, aug15, "5000").await;

        let service = create_performance_service(&pool);
        let consolidated = service
            .compute_consolidated(&[account_a, account_b], aug13, aug15, Some("USD"))
            .await
            .expect("compute_consolidated should succeed");

        assert_eq!(consolidated.base_currency, "USD");
        assert_eq!(consolidated.points.len(), 2);
        assert_eq!(consolidated.points[0].total_value_base, dec("10000"));
        assert_eq!(consolidated.points[0].covered_accounts, 1);
        assert_eq!(consolidated.points[1].total_value_base, dec("16000"));
        assert_eq!(consolidated.points[1].covered_accounts, 2);
        assert_eq!(consolidated.points[1].net_contribution_base, dec("5000"));

        assert_eq!(consolidated.net_contribution, dec("5000"));
        assert_eq!(consolidated.total_gain, dec("1000"));
        assert_eq!(consolidated.total_return_pct, Some(dec("10")));
        assert_eq!(consolidated.twr_pct, Some(dec("10")));
        assert_eq!(consolidated.data_quality, "partial");
        assert_eq!(consolidated.account_count, 2);
        assert_eq!(consolidated.covered_account_count, 2);
        assert_eq!(consolidated.skipped_accounts, 0);
    }

    #[tokio::test]
    async fn test_compute_consolidated_insufficient_data() {
        let pool = setup_test_db().await;
        let account_id = create_account(&pool, "Single Valuation").await;
        let aug13 = NaiveDate::from_ymd_opt(2026, 8, 13).expect("valid date");
        upsert_valuation(&pool, &account_id, aug13, "10000").await;

        let service = create_performance_service(&pool);
        let consolidated = service
            .compute_consolidated(&[account_id], aug13, aug13, Some("USD"))
            .await
            .expect("compute_consolidated should succeed");

        assert_eq!(consolidated.data_quality, "insufficient_data");
        assert!(consolidated.points.is_empty());
        assert_eq!(consolidated.total_return_pct, None);
    }

    #[tokio::test]
    async fn legacy_balances_and_sparse_cash_are_reconciled_without_writes() {
        let pool = setup_test_db().await;
        let id = create_account(&pool, "Legacy").await;
        let day = |d| NaiveDate::from_ymd_opt(2026, 1, d).unwrap();
        for (d, value) in [(1, "100"), (2, "100"), (4, "120")] {
            upsert_valuation(&pool, &id, day(d), value).await;
        }
        sqlx::query("UPDATE daily_account_valuation SET net_contribution=total_value, net_contribution_base=total_value_base").execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO activities(id,account_id,activity_type,activity_date,currency,amount) VALUES ('flow',?,'DEPOSIT','2026-01-03','USD','20')").bind(&id).execute(&pool).await.unwrap();
        let service = create_performance_service(&pool);
        for _ in 0..2 {
            let summary = service.compute_summary(&id, day(1), day(4)).await.unwrap();
            assert_eq!(summary.net_contribution, dec("20"));
            assert_eq!(summary.total_gain, Decimal::ZERO);
        }
        let existing = ValuationRepository::new(pool)
            .list_by_account(&id)
            .await
            .unwrap();
        assert_eq!(existing[1].net_contribution, dec("100"));
    }

    #[tokio::test]
    async fn mixed_currency_window_excludes_account_but_later_uniform_window_works() {
        let pool = setup_test_db().await;
        let id = create_account(&pool, "Mixed").await;
        let day = |d| NaiveDate::from_ymd_opt(2026, 1, d).unwrap();
        for d in 1..=3 {
            upsert_valuation(&pool, &id, day(d), "100").await;
        }
        sqlx::query("UPDATE daily_account_valuation SET base_currency='EUR' WHERE valuation_date>'2026-01-01'").execute(&pool).await.unwrap();
        let service = create_performance_service(&pool);
        let accounts = [id];
        let mixed = service
            .compute_consolidated(&accounts, day(1), day(3), Some("USD"))
            .await
            .unwrap();
        assert_eq!(mixed.skipped_accounts, 1);
        assert!(mixed.points.is_empty());
        let uniform = service
            .compute_consolidated(&accounts, day(2), day(3), None)
            .await
            .unwrap();
        assert_eq!(uniform.base_currency, "EUR");
        assert_eq!(uniform.points.len(), 2);
    }

    #[tokio::test]
    async fn mixed_currency_accounts_are_never_summed_and_change_before_window_is_excluded() {
        let pool = setup_test_db().await;
        let usd = create_account(&pool, "USD Account").await;
        let eur = create_account(&pool, "EUR Account").await;
        let day = |d| NaiveDate::from_ymd_opt(2026, 1, d).unwrap();
        for account in [&usd, &eur] {
            for d in 1..=4 {
                upsert_valuation(&pool, account, day(d), "100").await;
            }
        }
        sqlx::query("UPDATE daily_account_valuation SET base_currency='EUR' WHERE account_id=?")
            .bind(&eur)
            .execute(&pool)
            .await
            .unwrap();

        let service = create_performance_service(&pool);
        let accounts = [usd.clone(), eur.clone()];

        // An incompatible account is reported and excluded, never summed.
        let usd_view = service
            .compute_consolidated(&accounts, day(2), day(4), Some("USD"))
            .await
            .unwrap();
        assert_eq!(usd_view.skipped_accounts, 1);
        assert_eq!(usd_view.account_count, 1);
        assert_eq!(usd_view.data_quality, "partial");
        assert_eq!(usd_view.points.last().unwrap().total_value_base, dec("100"));

        // A currency change before the window still excludes the account for
        // the whole window instead of mixing values.
        sqlx::query(
            "UPDATE daily_account_valuation SET base_currency='USD' WHERE account_id=? AND valuation_date<'2026-01-03'",
        )
        .bind(&eur)
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query(
            "UPDATE daily_account_valuation SET base_currency='EUR' WHERE account_id=? AND valuation_date>='2026-01-03'",
        )
        .bind(&eur)
        .execute(&pool)
        .await
        .unwrap();
        let mixed = service
            .compute_consolidated(&accounts, day(1), day(4), Some("USD"))
            .await
            .unwrap();
        assert_eq!(mixed.skipped_accounts, 1);
        assert_eq!(mixed.account_count, 1);
        assert_eq!(mixed.data_quality, "partial");
    }
}
