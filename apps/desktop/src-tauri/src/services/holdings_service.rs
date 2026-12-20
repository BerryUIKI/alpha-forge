// Holdings service — aggregate open lots into current holdings with market
// values, cost basis, and gains. This is the primary read model for the
// portfolio dashboard.
//
// A holding = the sum of open lots for one asset in one account, enriched
// with the latest quoted price to compute market value and unrealized gains.

use std::collections::HashMap;
use std::sync::Arc;

use chrono::NaiveDate;
use domain::financial::{AssetKind, Holding, HoldingsSummary};
use rust_decimal::Decimal;

use crate::database::repositories::account_repository::AccountRepository;
use crate::database::repositories::asset_repository::{AssetRepository, QuoteRepository};
use crate::database::repositories::lot_repository::{LotDisposalRepository, LotRepository};
use crate::error::AppError;

pub struct HoldingsService {
    account_repo: Arc<AccountRepository>,
    asset_repo: Arc<AssetRepository>,
    quote_repo: Arc<QuoteRepository>,
    lot_repo: Arc<LotRepository>,
    disposal_repo: Arc<LotDisposalRepository>,
}

impl HoldingsService {
    pub fn new(
        account_repo: Arc<AccountRepository>,
        asset_repo: Arc<AssetRepository>,
        quote_repo: Arc<QuoteRepository>,
        lot_repo: Arc<LotRepository>,
        disposal_repo: Arc<LotDisposalRepository>,
    ) -> Self {
        Self {
            account_repo,
            asset_repo,
            quote_repo,
            lot_repo,
            disposal_repo,
        }
    }

    async fn cash_through(
        &self,
        id: &str,
        currency: &str,
        date: NaiveDate,
    ) -> Result<(Decimal, Decimal, Decimal, Decimal), AppError> {
        use crate::database::repositories::financial_support::{
            parse_decimal, parse_optional_decimal,
        };
        let mut cash = Decimal::ZERO;
        let mut contributed = Decimal::ZERO;
        let mut incoming = Decimal::ZERO;
        let mut outgoing = Decimal::ZERO;
        for entry in self.account_repo.posted_cash(id, date).await? {
            let kind = entry.activity_type.as_str();
            let external = matches!(
                kind,
                "DEPOSIT" | "WITHDRAWAL" | "TRANSFER_IN" | "TRANSFER_OUT"
            );
            let Some(raw) = entry.amount else {
                if external {
                    return Err(AppError::Validation("Missing cash flow amount".into()));
                }
                continue;
            };
            let mut amount = parse_decimal(&raw, "amount")?;
            if !entry.currency.eq_ignore_ascii_case(currency) {
                let rate = match parse_optional_decimal(entry.fx_rate, "fx_rate")? {
                    Some(rate) if rate > Decimal::ZERO => rate,
                    _ => {
                        self.get_fx_rate(&entry.currency, currency, entry.activity_date)
                            .await?
                    }
                };
                amount *= rate;
            }
            let signed = match kind {
                "WITHDRAWAL" | "TRANSFER_OUT" | "BUY" | "FEE" | "TAX" => -amount.abs(),
                "DEPOSIT" | "TRANSFER_IN" | "SELL" => amount.abs(),
                _ => amount,
            };
            cash += signed;
            if external {
                contributed += signed;
            }
            if external && entry.activity_date == date {
                if signed > Decimal::ZERO {
                    incoming += signed;
                } else {
                    outgoing -= signed;
                }
            }
        }
        Ok((cash, incoming, outgoing, contributed))
    }

    /// Compute current holdings for a single account as of `date`.
    pub async fn get_holdings(
        &self,
        account_id: &str,
        as_of_date: NaiveDate,
    ) -> Result<HoldingsSummary, AppError> {
        let account = self
            .account_repo
            .get(account_id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("account {account_id} not found")))?;

        let account_currency = &account.currency;
        let lots = self.lot_repo.opened_by(account_id, as_of_date).await?;
        let mut realized_by_asset = HashMap::<String, Decimal>::new();
        let mut realized_base = HashMap::<String, Decimal>::new();
        let mut future = HashMap::<String, (Decimal, Decimal)>::new();
        for d in self.disposal_repo.list_by_account(account_id).await? {
            if d.disposal_date > as_of_date {
                // Undo later FIFO reductions on the read model only.
                let adjustment = future.entry(d.lot_id).or_default();
                adjustment.0 += d.quantity;
                adjustment.1 += d.cost_basis;
            } else {
                *realized_by_asset.entry(d.asset_id.clone()).or_default() += d.realized_pnl;
                let gain = if &d.currency == account_currency {
                    d.realized_pnl
                } else if &d.base_currency == account_currency && d.fx_rate_to_base > Decimal::ZERO
                {
                    d.realized_pnl_base
                } else {
                    d.realized_pnl
                        * self
                            .get_fx_rate(&d.currency, account_currency, d.disposal_date)
                            .await?
                };
                *realized_base.entry(d.asset_id).or_default() += gain;
            }
        }
        let mut grouped = std::collections::BTreeMap::new();
        for mut lot in lots {
            if let Some((quantity, basis)) = future.get(&lot.id) {
                lot.remaining_quantity += *quantity;
                lot.remaining_cost_basis += *basis;
            }
            if !lot.remaining_quantity.is_zero() {
                grouped
                    .entry(lot.asset_id.clone())
                    .or_insert_with(Vec::new)
                    .push(lot);
            }
        }
        let ids: Vec<_> = grouped.keys().map(String::as_str).collect();
        let assets = self.asset_repo.by_ids(&ids).await?;
        let quote_map: HashMap<_, _> = self
            .quote_repo
            .latest_by_ids(&ids, as_of_date)
            .await?
            .into_iter()
            .map(|q| (q.asset_id.clone(), q))
            .collect();
        let (mut cash_balance, daily_inflow, daily_outflow, contributed) = self
            .cash_through(account_id, account_currency, as_of_date)
            .await?;
        if assets.len() != ids.len() {
            return Err(AppError::Validation("Missing held asset".into()));
        }
        let mut holdings = Vec::new();
        let mut rates = HashMap::new();
        // Cache lot-open-date conversions by (quote currency, open date) so
        // repeated lots do not re-query the same FX pair.
        let mut fx_cache: HashMap<(String, NaiveDate), Decimal> = HashMap::new();
        for asset in assets {
            let asset_id = &asset.id;
            let Some(asset_lots) = grouped.get(asset_id) else {
                continue;
            };
            let total_quantity: Decimal = asset_lots.iter().map(|l| l.remaining_quantity).sum();
            if total_quantity.is_zero() {
                continue;
            }

            let quote_currency = &asset.quote_ccy;
            let fx_rate = if quote_currency == account_currency {
                Decimal::ONE
            } else if let Some(rate) = rates.get(quote_currency) {
                *rate
            } else {
                let rate = self
                    .get_fx_rate(quote_currency, account_currency, as_of_date)
                    .await?;
                rates.insert(quote_currency.clone(), rate);
                rate
            };

            // Cash accounts: the quantity IS the cash balance
            if asset.kind == AssetKind::Investment && asset.quote_mode.to_string() == "MANUAL"
                || asset.kind == AssetKind::Other
            {
                cash_balance += total_quantity * fx_rate;
                continue;
            }

            // Total cost basis = sum of remaining_cost_basis across open lots
            let cost_basis: Decimal = asset_lots.iter().map(|l| l.remaining_cost_basis).sum();
            let mut cost_basis_base = Decimal::ZERO;
            for lot in asset_lots {
                let rate = if quote_currency == account_currency {
                    Decimal::ONE
                } else if let Some(rate) = lot.fx_rate_to_account.filter(|r| {
                    *r > Decimal::ZERO && lot.account_currency.as_ref() == Some(account_currency)
                }) {
                    rate
                } else if &lot.base_currency == account_currency
                    && lot.currency == *quote_currency
                    && lot.fx_rate_to_base > Decimal::ZERO
                {
                    lot.fx_rate_to_base
                } else {
                    let key = (quote_currency.clone(), lot.open_date);
                    match fx_cache.get(&key) {
                        Some(rate) => *rate,
                        None => {
                            let rate = self
                                .get_fx_rate(quote_currency, account_currency, lot.open_date)
                                .await?;
                            fx_cache.insert(key, rate);
                            rate
                        }
                    }
                };
                cost_basis_base += lot.remaining_cost_basis * rate;
            }

            // Market value from latest quote
            let (market_value, market_value_base) =
                if let Some(price) = quote_map.get(asset_id).map(|q| q.close) {
                    let mv = total_quantity * price;
                    let mv_base = mv * fx_rate;
                    (mv, mv_base)
                } else {
                    // No quote — use cost basis as fallback
                    (cost_basis, cost_basis_base)
                };

            let unrealized_gain = market_value - cost_basis;
            let unrealized_gain_base = market_value_base - cost_basis_base;
            let unrealized_gain_pct = if !cost_basis.is_zero() {
                Some((unrealized_gain * Decimal::ONE_HUNDRED) / cost_basis)
            } else {
                None
            };

            let realized_gain = realized_by_asset.get(asset_id).copied().unwrap_or_default();
            let realized_gain_base = realized_base.get(asset_id).copied().unwrap_or_default();
            let total_gain = unrealized_gain + realized_gain;
            let total_gain_pct = if !cost_basis.is_zero() {
                Some((total_gain * Decimal::ONE_HUNDRED) / cost_basis)
            } else {
                None
            };

            holdings.push(Holding {
                price_date: quote_map.get(asset_id).map(|q| q.day),
                account_id: account_id.to_string(),
                asset_id: asset_id.to_string(),
                asset_name: asset.name.clone(),
                asset_symbol: asset.display_code.clone(),
                asset_kind: asset.kind,
                currency: quote_currency.clone(),
                quantity: total_quantity,
                cost_basis,
                market_value,
                unrealized_gain,
                unrealized_gain_pct,
                realized_gain,
                total_gain,
                total_gain_pct,
                fx_rate,
                cost_basis_base,
                market_value_base,
                unrealized_gain_base,
                realized_gain_base,
                weight_pct: Decimal::ZERO, // computed after total
                open_lot_count: asset_lots.len() as u32,
            });
        }

        // Compute weights
        holdings.sort_by(|a, b| a.asset_id.cmp(&b.asset_id));
        let total_market_value_base: Decimal = holdings.iter().map(|h| h.market_value_base).sum();
        for h in &mut holdings {
            if !total_market_value_base.is_zero() {
                h.weight_pct = h.market_value_base * Decimal::ONE_HUNDRED / total_market_value_base;
            }
        }
        let total_cost_basis_base: Decimal = holdings.iter().map(|h| h.cost_basis_base).sum();
        let total_unrealized_gain_base = total_market_value_base - total_cost_basis_base;
        let total_realized_gain_base: Decimal = realized_base.values().copied().sum();

        Ok(HoldingsSummary {
            contributed,
            daily_inflow,
            daily_outflow,
            account_id: account_id.to_string(),
            as_of_date,
            base_currency: account_currency.clone(),
            total_market_value: total_market_value_base,
            total_cost_basis: total_cost_basis_base,
            total_unrealized_gain: total_unrealized_gain_base,
            total_realized_gain: total_realized_gain_base,
            total_market_value_base,
            total_cost_basis_base,
            total_unrealized_gain_base,
            total_realized_gain_base,
            holdings,
            cash_balance,
            cash_balance_base: cash_balance,
        })
    }

    /// Compute holdings for all non-archived accounts.
    pub async fn get_all_holdings(
        &self,
        as_of_date: NaiveDate,
    ) -> Result<Vec<HoldingsSummary>, AppError> {
        let accounts = self.account_repo.list().await?;
        let mut results = Vec::new();
        for account in &accounts {
            if account.is_archived {
                continue;
            }
            results.push(self.get_holdings(&account.id, as_of_date).await?);
        }
        Ok(results)
    }

    /// Look up FX conversion rate from `from_ccy` to `to_ccy` as of `as_of_date`.
    ///
    /// 1. If currencies match, returns 1.0.
    /// 2. Searches `assets` table for canonical `FX:{from_ccy}/{to_ccy}`. If found, gets the quote for `as_of_date` (or closest prior day).
    /// 3. If inverted pair `FX:{to_ccy}/{from_ccy}` is found, returns `1.0 / quote.close`.
    /// 4. Missing or invalid cross rates cannot be treated as parity.
    pub async fn get_fx_rate(
        &self,
        from_ccy: &str,
        to_ccy: &str,
        as_of_date: NaiveDate,
    ) -> Result<Decimal, AppError> {
        let from = from_ccy.trim().to_uppercase();
        let to = to_ccy.trim().to_uppercase();
        if from == to {
            return Ok(Decimal::ONE);
        }
        for (key, inverse) in [
            (format!("FX:{from}/{to}"), false),
            (format!("FX:{to}/{from}"), true),
        ] {
            if let Some(asset) = self.asset_repo.find_by_instrument_key(&key).await? {
                if let Some(q) = self
                    .quote_repo
                    .get_latest_quote_as_of(&asset.id, &as_of_date)
                    .await?
                {
                    if q.close > Decimal::ZERO {
                        return Ok(if inverse {
                            Decimal::ONE / q.close
                        } else {
                            q.close
                        });
                    }
                }
            }
        }
        Err(AppError::Validation(format!(
            "Missing exchange rate for {from}/{to} on {as_of_date}"
        )))
    }
}
