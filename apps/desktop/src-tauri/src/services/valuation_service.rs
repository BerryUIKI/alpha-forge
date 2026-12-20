// Valuation service — daily portfolio valuation time-series.
//
// Calculates the total value of an account on a given date by summing
// holdings (market value of open lots + cash) and persists the result
// as a `DailyAccountValuation` row. The valuation series powers the
// performance (XIRR, TWR) calculations.

use std::sync::Arc;

use chrono::NaiveDate;
use domain::financial::{
    BasisStatus, DailyAccountValuation, ExternalFlowSource, UpsertValuationInput, ValuationStatus,
};
use rust_decimal::Decimal;

use crate::database::repositories::account_repository::AccountRepository;
use crate::database::repositories::settings_repository::SettingsRepository;
use crate::database::repositories::valuation_repository::ValuationRepository;
use crate::error::AppError;

use super::holdings_service::HoldingsService;

#[derive(serde::Serialize)]
pub struct PortfolioOverview {
    pub summaries: Vec<domain::financial::HoldingsSummary>,
    pub unavailable: Vec<String>,
}

pub struct ValuationService {
    valuation_repo: Arc<ValuationRepository>,
    account_repo: Arc<AccountRepository>,
    holdings_service: Arc<HoldingsService>,
    settings_repo: Option<Arc<SettingsRepository>>,
}

impl ValuationService {
    pub fn new(
        valuation_repo: Arc<ValuationRepository>,
        account_repo: Arc<AccountRepository>,
        holdings_service: Arc<HoldingsService>,
    ) -> Self {
        Self {
            valuation_repo,
            account_repo,
            holdings_service,
            settings_repo: None,
        }
    }

    pub fn with_settings(
        valuation_repo: Arc<ValuationRepository>,
        account_repo: Arc<AccountRepository>,
        holdings_service: Arc<HoldingsService>,
        settings_repo: Arc<SettingsRepository>,
    ) -> Self {
        Self {
            valuation_repo,
            account_repo,
            holdings_service,
            settings_repo: Some(settings_repo),
        }
    }

    pub fn with_settings_repo(mut self, settings_repo: Arc<SettingsRepository>) -> Self {
        self.settings_repo = Some(settings_repo);
        self
    }

    pub async fn portfolio_overview(&self, date: NaiveDate) -> Result<PortfolioOverview, AppError> {
        let base = self.resolve_base_currency(None).await;
        if base.len() != 3 || !base.bytes().all(|c| c.is_ascii_uppercase()) {
            return Err(AppError::Validation("Invalid display currency".into()));
        }
        let mut summaries = Vec::new();
        let mut unavailable = Vec::new();
        for account in self
            .account_repo
            .list()
            .await?
            .into_iter()
            .filter(|a| !a.is_archived)
        {
            let result = self.account_in_base(&account.id, date, &base).await;
            match result {
                Ok(summary) => summaries.push(summary),
                Err(e) => {
                    tracing::warn!(code = e.code(), "Portfolio account unavailable");
                    unavailable.push(account.name);
                }
            }
        }
        let total: Decimal = summaries
            .iter()
            .map(|s| s.total_market_value_base + s.cash_balance_base)
            .sum();
        for h in summaries.iter_mut().flat_map(|s| &mut s.holdings) {
            h.weight_pct = if total.is_zero() {
                Decimal::ZERO
            } else {
                h.market_value_base * Decimal::ONE_HUNDRED / total
            };
        }
        Ok(PortfolioOverview {
            summaries,
            unavailable,
        })
    }

    async fn account_in_base(
        &self,
        id: &str,
        date: NaiveDate,
        base: &str,
    ) -> Result<domain::financial::HoldingsSummary, AppError> {
        let mut s = self.holdings_service.get_holdings(id, date).await?;
        let rate = self
            .holdings_service
            .get_fx_rate(&s.base_currency, base, date)
            .await?;
        s.base_currency = base.to_owned();
        s.cash_balance_base *= rate;
        s.total_market_value_base *= rate;
        s.total_cost_basis_base *= rate;
        s.total_unrealized_gain_base *= rate;
        s.total_realized_gain_base *= rate;
        for h in &mut s.holdings {
            h.cost_basis_base *= rate;
            h.market_value_base *= rate;
            h.unrealized_gain_base *= rate;
            h.realized_gain_base *= rate;
            h.fx_rate *= rate;
        }
        Ok(s)
    }

    /// Resolves the effective base currency (explicit override -> app_settings -> "USD").
    pub async fn resolve_base_currency(&self, explicit: Option<&str>) -> String {
        if let Some(ccy) = explicit {
            let trimmed = ccy.trim();
            if !trimmed.is_empty() {
                return trimmed.to_uppercase();
            }
        }

        if let Some(ref settings) = self.settings_repo {
            if let Ok(Some(val)) = settings.get("financial.base_currency").await {
                let trimmed = val.trim();
                if !trimmed.is_empty() {
                    return trimmed.to_uppercase();
                }
            }
        }

        "USD".to_string()
    }

    /// Calculate and persist one day's valuation for an account using default or configured base currency.
    pub async fn calculate_day(
        &self,
        account_id: &str,
        date: NaiveDate,
    ) -> Result<DailyAccountValuation, AppError> {
        self.calculate_day_with_base_currency(account_id, date, None)
            .await
    }

    /// Calculate and persist one day's valuation for an account with optional explicit base currency.
    pub async fn calculate_day_with_base_currency(
        &self,
        account_id: &str,
        date: NaiveDate,
        base_currency: Option<&str>,
    ) -> Result<DailyAccountValuation, AppError> {
        let account = self
            .account_repo
            .get(account_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("account {account_id} not found")))?;

        let base_currency = self.resolve_base_currency(base_currency).await;
        let fx_rate_to_base = if account.currency == base_currency {
            Decimal::ONE
        } else {
            self.holdings_service
                .get_fx_rate(&account.currency, &base_currency, date)
                .await?
        };

        let holdings = self.holdings_service.get_holdings(account_id, date).await?;
        let cash_balance = holdings.cash_balance;
        let investment_market_value = holdings.total_market_value;
        let total_value = cash_balance + investment_market_value;
        let cost_basis = holdings.total_cost_basis;
        let net_contribution = holdings.daily_inflow - holdings.daily_outflow;

        let cash_balance_base = cash_balance * fx_rate_to_base;
        let investment_market_value_base = investment_market_value * fx_rate_to_base;
        let total_value_base = total_value * fx_rate_to_base;
        let cost_basis_base = cost_basis * fx_rate_to_base;
        let net_contribution_base = net_contribution * fx_rate_to_base;

        // Determine valuation quality
        let (value_status, basis_status) =
            self.determine_status(&holdings, investment_market_value, cost_basis);

        self.valuation_repo
            .upsert(UpsertValuationInput {
                account_id: account_id.to_string(),
                valuation_date: date,
                account_currency: account.currency.clone(),
                base_currency: base_currency.clone(),
                fx_rate_to_base,
                cash_balance,
                investment_market_value,
                total_value,
                cost_basis,
                net_contribution,
                cash_balance_base,
                investment_market_value_base,
                total_value_base,
                cost_basis_base,
                net_contribution_base,
                external_inflow_base: holdings.daily_inflow * fx_rate_to_base,
                external_outflow_base: holdings.daily_outflow * fx_rate_to_base,
                performance_eligible_value_base: total_value_base,
                external_flow_source: if holdings.daily_inflow.is_zero()
                    && holdings.daily_outflow.is_zero()
                {
                    ExternalFlowSource::NoFlow
                } else {
                    ExternalFlowSource::ActivityDerived
                },
                value_status,
                basis_status,
            })
            .await
    }

    /// Get a single valuation row.
    pub async fn get_valuation(
        &self,
        account_id: &str,
        date: &str,
    ) -> Result<Option<DailyAccountValuation>, AppError> {
        self.valuation_repo.get(account_id, date).await
    }

    /// Get the full valuation series for an account.
    pub async fn get_valuation_series(
        &self,
        account_id: &str,
    ) -> Result<Vec<DailyAccountValuation>, AppError> {
        self.valuation_repo.list_by_account(account_id).await
    }

    /// Calculate and persist valuations for all active accounts on a date.
    pub async fn calculate_all(
        &self,
        date: NaiveDate,
    ) -> Result<Vec<DailyAccountValuation>, AppError> {
        self.calculate_all_with_base_currency(date, None).await
    }

    /// Calculate and persist valuations for all active accounts on a date with optional base currency.
    pub async fn calculate_all_with_base_currency(
        &self,
        date: NaiveDate,
        base_currency: Option<&str>,
    ) -> Result<Vec<DailyAccountValuation>, AppError> {
        let accounts = self.account_repo.list().await?;
        let mut results = Vec::new();
        for account in &accounts {
            if account.is_archived {
                continue;
            }
            results.push(
                self.calculate_day_with_base_currency(&account.id, date, base_currency)
                    .await?,
            );
        }
        Ok(results)
    }

    fn determine_status(
        &self,
        holdings: &domain::financial::HoldingsSummary,
        _investment_market_value: Decimal,
        _cost_basis: Decimal,
    ) -> (ValuationStatus, BasisStatus) {
        let all_priced = holdings.holdings.iter().all(|h| h.price_date.is_some());
        let all_basis_known = holdings
            .holdings
            .iter()
            .all(|h| h.cost_basis > Decimal::ZERO);

        // Empty holdings must be checked before the vacuous `.all()` results:
        // an empty slice makes `all_priced`/`all_basis_known` true, which
        // would otherwise mislabel empty accounts as Complete.
        let value_status = if holdings.holdings.is_empty() && holdings.cash_balance.is_zero() {
            ValuationStatus::Unavailable
        } else if all_priced {
            ValuationStatus::Complete
        } else {
            ValuationStatus::PartialUnpriced
        };

        let basis_status = if holdings.holdings.is_empty() {
            BasisStatus::NotApplicable
        } else if all_basis_known {
            BasisStatus::Complete
        } else {
            BasisStatus::PartialUnknown
        };

        (value_status, basis_status)
    }
}
