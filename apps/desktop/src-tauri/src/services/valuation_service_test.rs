// Tests for ValuationService.
//
// Covers calculate_day, get_valuation, get_valuation_series, and calculate_all
// with empty accounts, holdings with quotes, and error cases.

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use rust_decimal::Decimal;
    use std::sync::Arc;

    use crate::database::repositories::account_repository::AccountRepository;
    use crate::database::repositories::asset_repository::{AssetRepository, QuoteRepository};
    use crate::database::repositories::lot_repository::{LotDisposalRepository, LotRepository};
    use crate::database::repositories::test_support::setup_test_db;
    use crate::database::repositories::valuation_repository::ValuationRepository;
    use crate::error::AppError;
    use crate::services::holdings_service::HoldingsService;
    use crate::services::valuation_service::ValuationService;
    use domain::financial::{
        AccountType, AssetKind, BasisStatus, CostBasisMethod, CreateAccountInput, CreateAssetInput,
        CreateLotInput, InstrumentType, QuoteMode, TrackingMode, UpsertQuoteInput, ValuationStatus,
    };

    fn dec(value: &str) -> Decimal {
        Decimal::from_str_exact(value).expect("valid decimal")
    }

    fn create_holdings_service(pool: &sqlx::SqlitePool) -> Arc<HoldingsService> {
        let account_repo = Arc::new(AccountRepository::new(pool.clone()));
        let asset_repo = Arc::new(AssetRepository::new(pool.clone()));
        let quote_repo = Arc::new(QuoteRepository::new(pool.clone()));
        let lot_repo = Arc::new(LotRepository::new(pool.clone()));
        let disposal_repo = Arc::new(LotDisposalRepository::new(pool.clone()));
        Arc::new(HoldingsService::new(
            account_repo,
            asset_repo,
            quote_repo,
            lot_repo,
            disposal_repo,
        ))
    }

    fn create_valuation_service(pool: &sqlx::SqlitePool) -> ValuationService {
        let valuation_repo = Arc::new(ValuationRepository::new(pool.clone()));
        let account_repo = Arc::new(AccountRepository::new(pool.clone()));
        let holdings_service = create_holdings_service(pool);
        ValuationService::new(valuation_repo, account_repo, holdings_service)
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

    async fn create_asset(pool: &sqlx::SqlitePool) -> String {
        let repo = AssetRepository::new(pool.clone());
        let asset = repo
            .create(CreateAssetInput {
                kind: AssetKind::Investment,
                name: Some("Apple Inc".to_string()),
                display_code: Some("AAPL".to_string()),
                notes: None,
                is_active: true,
                quote_mode: QuoteMode::Market,
                quote_ccy: "USD".to_string(),
                instrument_type: Some(InstrumentType::Equity),
                instrument_symbol: Some("AAPL".to_string()),
                instrument_exchange_mic: Some("XNAS".to_string()),
                provider_config: None,
            })
            .await
            .expect("Failed to create asset");
        asset.id
    }

    async fn create_lot(
        pool: &sqlx::SqlitePool,
        account_id: &str,
        asset_id: &str,
        quantity: &str,
        cost_per_unit: &str,
    ) -> String {
        let repo = LotRepository::new(pool.clone());
        let lot = repo
            .create(CreateLotInput {
                account_id: account_id.to_string(),
                asset_id: asset_id.to_string(),
                open_date: NaiveDate::from_ymd_opt(2026, 8, 13).expect("valid date"),
                open_activity_id: None,
                original_quantity: dec(quantity),
                cost_per_unit: dec(cost_per_unit),
                original_cost_basis: dec(cost_per_unit) * dec(quantity),
                fee_allocated: dec("0"),
                currency: "USD".to_string(),
                base_currency: "USD".to_string(),
                fx_rate_to_base: dec("1"),
                fx_rate_to_account: None,
                account_currency: None,
                cost_basis_method: CostBasisMethod::Fifo,
            })
            .await
            .expect("Failed to create lot");
        lot.id
    }

    async fn insert_quote(pool: &sqlx::SqlitePool, asset_id: &str, date: NaiveDate, close: &str) {
        let repo = QuoteRepository::new(pool.clone());
        repo.upsert(UpsertQuoteInput {
            asset_id: asset_id.to_string(),
            day: date,
            source: "market".to_string(),
            open: None,
            high: None,
            low: None,
            close: dec(close),
            adjclose: None,
            volume: None,
            currency: "USD".to_string(),
            notes: None,
        })
        .await
        .expect("Failed to insert quote");
    }

    // ── Tests ───────────────────────────────────────────────────────────────────

    #[tokio::test]
    async fn test_calculate_day_empty_account() {
        let pool = setup_test_db().await;
        let account_id = create_account(&pool, "Empty Account").await;
        let service = create_valuation_service(&pool);

        let date = NaiveDate::from_ymd_opt(2026, 8, 13).expect("valid date");
        let valuation = service
            .calculate_day(&account_id, date)
            .await
            .expect("calculate_day should succeed for empty account");

        assert_eq!(valuation.account_id, account_id);
        assert_eq!(valuation.total_value, Decimal::ZERO);
        assert_eq!(valuation.cash_balance, Decimal::ZERO);
        assert_eq!(valuation.investment_market_value, Decimal::ZERO);
        assert_eq!(valuation.value_status, ValuationStatus::Unavailable);
        assert_eq!(valuation.basis_status, BasisStatus::NotApplicable);
    }

    #[tokio::test]
    async fn test_calculate_day_with_holdings() {
        let pool = setup_test_db().await;
        let account_id = create_account(&pool, "Holding Account").await;
        let asset_id = create_asset(&pool).await;
        let date = NaiveDate::from_ymd_opt(2026, 8, 13).expect("valid date");

        // Create a lot of 10 shares @ $100, then insert a quote of $150
        create_lot(&pool, &account_id, &asset_id, "10", "100").await;
        insert_quote(&pool, &asset_id, date, "150").await;

        let service = create_valuation_service(&pool);
        let valuation = service
            .calculate_day(&account_id, date)
            .await
            .expect("calculate_day should succeed");

        assert_eq!(valuation.account_id, account_id);
        assert_eq!(valuation.total_value, dec("1500")); // 10 * 150
        assert_eq!(valuation.cash_balance, Decimal::ZERO);
        assert_eq!(valuation.investment_market_value, dec("1500"));
        assert_eq!(valuation.value_status, ValuationStatus::Complete);
        assert_eq!(valuation.basis_status, BasisStatus::Complete);
    }

    #[tokio::test]
    async fn test_calculate_day_account_not_found() {
        let pool = setup_test_db().await;
        let service = create_valuation_service(&pool);

        let date = NaiveDate::from_ymd_opt(2026, 8, 13).expect("valid date");
        let result = service.calculate_day("non-existent-id", date).await;

        assert!(result.is_err());
        match result.unwrap_err() {
            AppError::NotFound(msg) => assert!(msg.contains("not found")),
            _ => panic!("Expected NotFound error"),
        }
    }

    #[tokio::test]
    async fn test_calculate_day_persists_and_retrievable() {
        let pool = setup_test_db().await;
        let account_id = create_account(&pool, "Persist Test").await;
        let asset_id = create_asset(&pool).await;
        let date = NaiveDate::from_ymd_opt(2026, 8, 13).expect("valid date");

        create_lot(&pool, &account_id, &asset_id, "5", "50").await;
        insert_quote(&pool, &asset_id, date, "60").await;

        let service = create_valuation_service(&pool);
        let calculated = service
            .calculate_day(&account_id, date)
            .await
            .expect("calculate_day should succeed");

        let retrieved = service
            .get_valuation(&account_id, "2026-08-13")
            .await
            .expect("get_valuation should succeed")
            .expect("valuation should exist after persist");

        assert_eq!(retrieved.account_id, calculated.account_id);
        assert_eq!(retrieved.valuation_date, calculated.valuation_date);
        assert_eq!(retrieved.total_value, calculated.total_value);
        assert_eq!(
            retrieved.investment_market_value,
            calculated.investment_market_value
        );
        assert_eq!(retrieved.value_status, calculated.value_status);
    }

    #[tokio::test]
    async fn test_calculate_all() {
        let pool = setup_test_db().await;
        let account1_id = create_account(&pool, "Account 1").await;
        let account2_id = create_account(&pool, "Account 2").await;
        let asset_id = create_asset(&pool).await;
        let date = NaiveDate::from_ymd_opt(2026, 8, 13).expect("valid date");

        // Add lots to both accounts
        create_lot(&pool, &account1_id, &asset_id, "10", "100").await;
        create_lot(&pool, &account2_id, &asset_id, "20", "50").await;
        insert_quote(&pool, &asset_id, date, "100").await;

        let service = create_valuation_service(&pool);
        let valuations = service
            .calculate_all(date)
            .await
            .expect("calculate_all should succeed");

        assert_eq!(
            valuations.len(),
            2,
            "should return valuations for both accounts"
        );
    }

    #[tokio::test]
    async fn test_get_valuation_series() {
        let pool = setup_test_db().await;
        let account_id = create_account(&pool, "Series Test").await;
        let asset_id = create_asset(&pool).await;

        let aug13 = NaiveDate::from_ymd_opt(2026, 8, 13).expect("valid date");
        let aug14 = NaiveDate::from_ymd_opt(2026, 8, 14).expect("valid date");
        let aug15 = NaiveDate::from_ymd_opt(2026, 8, 15).expect("valid date");

        create_lot(&pool, &account_id, &asset_id, "10", "100").await;
        insert_quote(&pool, &asset_id, aug13, "100").await;
        insert_quote(&pool, &asset_id, aug14, "110").await;
        insert_quote(&pool, &asset_id, aug15, "120").await;

        let service = create_valuation_service(&pool);

        service
            .calculate_day(&account_id, aug13)
            .await
            .expect("day 1");
        service
            .calculate_day(&account_id, aug14)
            .await
            .expect("day 2");
        service
            .calculate_day(&account_id, aug15)
            .await
            .expect("day 3");

        let series = service
            .get_valuation_series(&account_id)
            .await
            .expect("get_valuation_series should succeed");

        assert_eq!(series.len(), 3, "should return 3 valuations");
        assert_eq!(series[0].valuation_date, aug13);
        assert_eq!(series[1].valuation_date, aug14);
        assert_eq!(series[2].valuation_date, aug15);
    }

    #[tokio::test]
    async fn test_calculate_day_with_custom_base_currency_and_fx() {
        let pool = setup_test_db().await;
        let account_repo = AccountRepository::new(pool.clone());
        let asset_repo = AssetRepository::new(pool.clone());
        let settings_repo = Arc::new(
            crate::database::repositories::settings_repository::SettingsRepository::new(
                pool.clone(),
            ),
        );

        // Create EUR account
        let account = account_repo
            .create(CreateAccountInput {
                workspace_id: None,
                name: "EUR Portfolio".to_string(),
                account_type: AccountType::Securities,
                group_name: None,
                currency: "EUR".to_string(),
                is_default: false,
                platform_id: None,
                account_number: None,
                tracking_mode: TrackingMode::Transactions,
            })
            .await
            .expect("EUR account created");

        // Create EUR stock asset
        let asset = asset_repo
            .create(CreateAssetInput {
                kind: AssetKind::Investment,
                name: Some("Siemens AG".to_string()),
                display_code: Some("SIE.DE".to_string()),
                notes: None,
                is_active: true,
                quote_mode: QuoteMode::Market,
                quote_ccy: "EUR".to_string(),
                instrument_type: Some(InstrumentType::Equity),
                instrument_symbol: Some("SIE.DE".to_string()),
                instrument_exchange_mic: Some("XETR".to_string()),
                provider_config: None,
            })
            .await
            .expect("Asset created");

        let aug15 = NaiveDate::from_ymd_opt(2026, 8, 15).expect("valid date");

        // Lot: 10 shares @ 100 EUR = 1000 EUR
        create_lot(&pool, &account.id, &asset.id, "10", "100").await;
        // Quote: 150 EUR -> Market value = 1500 EUR
        insert_quote(&pool, &asset.id, aug15, "150").await;

        let coverage = create_valuation_service(&pool)
            .portfolio_overview(aug15)
            .await
            .unwrap();
        assert_eq!(coverage.unavailable, vec!["EUR Portfolio"]);
        assert!(coverage.summaries.is_empty());

        // Create FX Asset FX:EUR/USD with rate 1.10
        let fx_asset = asset_repo
            .create(CreateAssetInput {
                kind: AssetKind::Fx,
                name: Some("EUR/USD".to_string()),
                display_code: Some("EUR/USD".to_string()),
                notes: None,
                is_active: true,
                quote_mode: QuoteMode::Market,
                quote_ccy: "USD".to_string(),
                instrument_type: Some(InstrumentType::Fx),
                instrument_symbol: Some("EUR".to_string()),
                instrument_exchange_mic: None,
                provider_config: None,
            })
            .await
            .expect("FX asset created");

        insert_quote(&pool, &fx_asset.id, aug15, "1.10").await;

        // Configure app_settings financial.base_currency to USD
        settings_repo
            .set("financial.base_currency", "USD")
            .await
            .expect("set base_currency setting");

        let valuation_repo = Arc::new(ValuationRepository::new(pool.clone()));
        let account_repo_arc = Arc::new(account_repo);
        let holdings_service = create_holdings_service(&pool);

        let service = ValuationService::new(valuation_repo, account_repo_arc, holdings_service)
            .with_settings_repo(settings_repo);

        // Calculate day with setting-configured base currency (USD)
        let val = service
            .calculate_day(&account.id, aug15)
            .await
            .expect("calculation succeeds");

        assert_eq!(val.account_currency, "EUR");
        assert_eq!(val.base_currency, "USD");
        // Rate is 1.10
        assert_eq!(val.fx_rate_to_base, dec("1.10"));
        // Market value in EUR is 1500, in USD is 1500 * 1.10 = 1650
        assert_eq!(val.investment_market_value, dec("1500"));
        assert_eq!(val.investment_market_value_base, dec("1650"));
        // Cost basis in EUR is 1000, in USD is 1000 * 1.10 = 1100
        assert_eq!(val.cost_basis, dec("1000"));
        assert_eq!(val.cost_basis_base, dec("1100"));
        let usd = create_account(&pool, "USD Portfolio").await;
        let equity = create_asset(&pool).await;
        create_lot(&pool, &usd, &equity, "10", "100").await;
        insert_quote(&pool, &equity, aug15, "165").await;
        let overview = service.portfolio_overview(aug15).await.unwrap();
        assert!(overview.unavailable.is_empty());
        assert_eq!(overview.summaries.len(), 2);
        for summary in overview.summaries {
            assert_eq!(summary.total_market_value_base, dec("1650"));
            assert_eq!(summary.holdings[0].weight_pct, dec("50"));
        }
        // The same EUR security is also held in the USD account.
        let day = NaiveDate::from_ymd_opt(2026, 8, 16).unwrap();
        let opened = NaiveDate::from_ymd_opt(2026, 8, 13).unwrap();
        insert_quote(&pool, &fx_asset.id, opened, "1.2").await;
        insert_quote(&pool, &fx_asset.id, day, "1.2").await;
        insert_quote(&pool, &asset.id, day, "100").await;
        insert_quote(&pool, &equity, day, "100").await;
        create_lot(&pool, &usd, &asset.id, "10", "100").await;
        let mixed = service.calculate_day(&usd, day).await.unwrap();
        assert_eq!(mixed.total_value_base, dec("2200"));
        assert_eq!(mixed.cost_basis_base, dec("2200"));
        let all = service.portfolio_overview(day).await.unwrap();
        assert_eq!(
            all.summaries
                .iter()
                .map(|a| a.total_market_value_base)
                .sum::<Decimal>(),
            dec("3400")
        );
        assert_eq!(
            all.summaries
                .iter()
                .flat_map(|a| &a.holdings)
                .map(|h| h.weight_pct)
                .sum::<Decimal>()
                .round_dp(6),
            dec("100")
        );
    }

    #[tokio::test]
    async fn posted_cash_to_performance_excludes_opening_capital() {
        let pool = setup_test_db().await;
        let account = create_account(&pool, "Cash").await;
        let service = create_valuation_service(&pool);
        let performance = crate::services::performance_service::PerformanceService::new(
            Arc::new(ValuationRepository::new(pool.clone())),
            Arc::new(AccountRepository::new(pool.clone())),
        );
        let day = |d| NaiveDate::from_ymd_opt(2026, 8, d).unwrap();
        for (d, kind, amount, status) in [
            (1, "DEPOSIT", "100", "POSTED"),
            (2, "DEPOSIT", "200", "PENDING"),
            (3, "WITHDRAWAL", "10", "POSTED"),
            (4, "DEPOSIT", "20", "POSTED"),
        ] {
            sqlx::query("INSERT INTO activities(id,account_id,activity_date,activity_type,amount,status,currency) VALUES (?,?,?,?,?,?,'USD')")
            .bind(d.to_string()).bind(&account).bind(day(d)).bind(kind).bind(amount).bind(status).execute(&pool).await.unwrap();
        }
        for (d, value) in [(1, 100), (2, 100), (3, 90), (4, 110), (2, 100)] {
            let row = service.calculate_day(&account, day(d)).await.unwrap();
            assert_eq!(row.total_value, Decimal::from(value));
        }
        for end in [2, 4] {
            let result = performance
                .compute_summary(&account, day(1), day(end))
                .await
                .unwrap();
            assert_eq!(result.total_return_pct, Some(Decimal::ZERO));
            assert_eq!(result.twr_pct, Some(Decimal::ZERO));
            let global = performance
                .compute_consolidated(std::slice::from_ref(&account), day(1), day(end), None)
                .await
                .unwrap();
            assert_eq!(global.total_gain, Decimal::ZERO);
        }
    }

    #[tokio::test]
    async fn cost_fallback_and_observed_zero_have_different_quality() {
        let pool = setup_test_db().await;
        let account = create_account(&pool, "Coverage").await;
        let asset = create_asset(&pool).await;
        let date = NaiveDate::from_ymd_opt(2026, 8, 14).unwrap();
        create_lot(&pool, &account, &asset, "1", "100").await;
        let service = create_valuation_service(&pool);
        let estimate = service.calculate_day(&account, date).await.unwrap();
        assert_eq!(estimate.value_status, ValuationStatus::PartialUnpriced);
        insert_quote(&pool, &asset, date, "0").await;
        let observed = service.calculate_day(&account, date).await.unwrap();
        assert_eq!(observed.total_value, Decimal::ZERO);
        assert_eq!(observed.value_status, ValuationStatus::Complete);
    }

    #[tokio::test]
    async fn paired_transfers_cancel_in_portfolio_returns() {
        let pool = setup_test_db().await;
        let accounts = [
            create_account(&pool, "A").await,
            create_account(&pool, "B").await,
        ];
        let service = create_valuation_service(&pool);
        let day = |d| NaiveDate::from_ymd_opt(2026, 8, d).unwrap();
        for (index, id) in accounts.iter().enumerate() {
            for (d, kind, amount) in [
                (1, "DEPOSIT", "100"),
                (
                    2,
                    if index == 0 {
                        "TRANSFER_OUT"
                    } else {
                        "TRANSFER_IN"
                    },
                    "25",
                ),
            ] {
                sqlx::query("INSERT INTO activities(id,account_id,activity_date,activity_type,amount,status,currency) VALUES (?,?,?,?,?,'POSTED','USD')")
                    .bind(format!("{index}-{d}")).bind(id).bind(day(d)).bind(kind).bind(amount).execute(&pool).await.unwrap();
                service.calculate_day(id, day(d)).await.unwrap();
            }
        }
        let performance = crate::services::performance_service::PerformanceService::new(
            Arc::new(ValuationRepository::new(pool.clone())),
            Arc::new(AccountRepository::new(pool)),
        );
        let result = performance
            .compute_consolidated(&accounts, day(1), day(2), None)
            .await
            .unwrap();
        assert_eq!(result.net_contribution, Decimal::ZERO);
        assert_eq!(result.total_gain, Decimal::ZERO);
        assert_eq!(result.end_value, dec("200"));
    }
}
