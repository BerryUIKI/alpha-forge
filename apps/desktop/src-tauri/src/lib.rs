#![allow(clippy::double_must_use)]

pub mod agent;
pub mod app;
pub mod artifacts;
pub mod commands;
pub mod config;
pub mod database;
pub mod documents;
pub mod error;
pub mod goose;
pub mod plugins;
pub mod providers;
pub mod security;
pub mod services;
pub mod telemetry;
pub mod windows;

use app::state::AppState;
use tauri::{Emitter, Manager};
use tracing::info;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    telemetry::init();

    info!("AlphaForge starting");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .manage(app::readiness::AppReadiness::default())
        .setup(|app| {
            let handle = app.handle().clone();
            let readiness = app.state::<app::readiness::AppReadiness>().inner().clone();

            tauri::async_runtime::spawn(async move {
                match app::bootstrap::init_database(&handle).await {
                    Ok(pool) => match AppState::new(pool, handle.clone()) {
                        Ok(state) => {
                            if let Err(error) = state.plugin_service.sync_bundled_plugins().await {
                                tracing::error!(
                                    error_code = error.code(),
                                    "bundled plugin synchronization failed"
                                );
                            }
                            handle.manage(state);
                            readiness.mark_ready();
                            info!("app state initialized");

                            if let Err(e) = handle.emit("app:ready", ()) {
                                tracing::error!("failed to emit app:ready event: {}", e);
                            }
                        }
                        Err(error) => {
                            readiness.mark_failed(error.code());
                            if let Err(e) = handle.emit("app:init-failed", error.code()) {
                                tracing::error!("failed to emit app:init-failed event: {}", e);
                            }
                            tracing::error!(
                                error_code = error.code(),
                                "app state initialization failed"
                            );
                        }
                    },
                    Err(error) => {
                        readiness.mark_failed(error.code());
                        if let Err(e) = handle.emit("app:init-failed", error.code()) {
                            tracing::error!("failed to emit app:init-failed event: {}", e);
                        }
                        tracing::error!(
                            error_code = error.code(),
                            "database initialization failed"
                        );
                    }
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // System commands
            commands::system::get_app_status,
            commands::system::get_system_info,
            commands::system::get_config_dir,
            commands::system::get_data_dir,
            commands::system::check_database_health,
            commands::system::export_local_backup,
            commands::system::check_for_update,
            // Settings commands
            commands::settings::health_check,
            commands::settings::get_app_info,
            commands::settings::get_setting,
            commands::settings::set_setting,
            commands::settings::delete_setting,
            commands::settings::list_settings,
            // Credentials commands (secure OS keychain storage)
            commands::credentials::save_openai_api_key,
            commands::credentials::has_openai_api_key,
            commands::credentials::delete_openai_api_key,
            // Workspace commands
            commands::workspace::create_workspace,
            commands::workspace::list_workspaces,
            commands::workspace::get_workspace,
            commands::workspace::update_workspace,
            commands::workspace::delete_workspace,
            // Agent commands
            commands::agent::create_agent_task,
            commands::agent::get_agent_task,
            commands::agent::list_agent_tasks,
            commands::agent::get_task_events,
            commands::agent::queue_agent_task,
            commands::agent::start_agent_task,
            commands::agent::cancel_agent_task,
            // Research commands
            commands::research::create_research_project,
            commands::research::get_research_project,
            commands::research::list_research_projects,
            commands::research::search_workspace,
            commands::research::archive_research_project,
            commands::research::complete_research_project,
            commands::research::delete_research_project,
            commands::research::create_research_document,
            commands::research::get_research_document,
            commands::research::list_research_documents,
            commands::research::delete_research_document,
            commands::research::import_research_pdf,
            commands::research::import_research_web_page,
            commands::research::search_research_document,
            commands::research::semantic_search_research_document,
            commands::research::create_research_source,
            commands::research::list_research_sources,
            commands::research::create_research_note,
            commands::research::list_research_notes,
            commands::research::delete_research_note,
            commands::research::create_research_report,
            commands::research::get_research_report,
            commands::research::list_research_reports,
            commands::research::delete_research_report,
            commands::research::fetch_sec_company_filings,
            // Thesis commands
            commands::thesis::create_thesis,
            commands::thesis::get_thesis,
            commands::thesis::list_theses,
            commands::thesis::activate_thesis,
            commands::thesis::start_thesis_validation,
            commands::thesis::complete_thesis_validation,
            commands::thesis::update_thesis_confidence,
            commands::thesis::close_thesis,
            commands::thesis::delete_thesis,
            commands::thesis::link_thesis_asset,
            commands::thesis::add_thesis_evidence,
            commands::thesis::list_thesis_evidence,
            commands::thesis::delete_thesis_evidence,
            commands::thesis::list_thesis_confidence_history,
            // Knowledge graph commands
            commands::knowledge_graph::create_knowledge_entity,
            commands::knowledge_graph::list_knowledge_entities,
            commands::knowledge_graph::create_knowledge_relationship,
            commands::knowledge_graph::list_knowledge_relationships,
            commands::knowledge_graph::link_thesis_knowledge_entity,
            commands::knowledge_graph::list_thesis_knowledge_links,
            // Plugin commands
            commands::plugins::list_plugins,
            commands::plugins::set_plugin_enabled,
            commands::plugins::create_plugin_artifact,
            // Artifacts commands
            commands::artifacts::create_artifact,
            commands::artifacts::get_artifact,
            commands::artifacts::list_artifacts,
            commands::artifacts::list_task_artifacts,
            commands::artifacts::start_artifact_generation,
            commands::artifacts::complete_artifact_generation,
            commands::artifacts::fail_artifact_generation,
            commands::artifacts::start_viewing_artifact,
            commands::artifacts::close_artifact,
            commands::artifacts::delete_artifact,
            commands::artifacts::list_open_artifacts,
            // Option commands
            commands::options::fetch_option_chain,
            commands::options::import_option_chain_file,
            commands::options::get_option_chain,
            commands::options::list_option_chains,
            commands::options::delete_option_chain,
            commands::options::create_option_contract,
            commands::options::get_option_contract,
            commands::options::list_option_contracts,
            commands::options::delete_option_contract,
            commands::options::create_option_strategy,
            commands::options::get_option_strategy,
            commands::options::list_option_strategies,
            commands::options::update_option_strategy,
            commands::options::delete_option_strategy,
            commands::options::calculate_greeks,
            commands::options::calculate_option_price,
            commands::options::calculate_implied_volatility,
            // Financial commands (Phase 2 — Wealthfolio port)
            commands::financial::get_holdings,
            commands::financial::get_all_holdings,
            commands::financial::get_portfolio_overview,
            commands::financial::record_sell,
            commands::financial::get_open_lots,
            commands::financial::get_open_lots_for_account,
            commands::financial::calculate_valuation_day,
            commands::financial::get_valuation,
            commands::financial::get_valuation_series,
            commands::financial::calculate_all_valuations,
            commands::financial::compute_performance_summary,
            commands::financial::get_performance_time_series,
            commands::financial::compute_consolidated_performance,
            commands::financial::get_allocation,
            commands::financial::check_allocation_constraints,
            commands::financial::create_snapshot,
            commands::financial::get_snapshot,
            commands::financial::list_snapshots,
            commands::financial::delete_snapshot,
            commands::financial::compute_net_worth,
            // Financial CRUD commands (Phase 3.5 — repository-level)
            commands::financial_crud::create_platform,
            commands::financial_crud::list_platforms,
            commands::financial_crud::get_platform,
            commands::financial_crud::create_financial_account,
            commands::financial_crud::list_financial_accounts,
            commands::financial_crud::list_all_financial_accounts,
            commands::financial_crud::get_financial_account,
            commands::financial_crud::archive_financial_account,
            commands::financial_crud::create_asset,
            commands::financial_crud::get_asset,
            commands::financial_crud::find_asset_by_instrument_key,
            commands::financial_crud::list_active_assets,
            commands::financial_crud::upsert_quote,
            commands::financial_crud::get_quote_for_day,
            commands::financial_crud::list_active_quote_summaries,
            commands::financial_crud::list_quotes_for_asset,
            commands::financial_crud::refresh_asset_quote,
            commands::financial_crud::refresh_all_active_quotes,
            commands::financial_crud::create_activity,
            commands::financial_crud::get_activity,
            commands::financial_crud::list_activities_by_account,
            commands::financial_crud::list_activities_by_asset,
            commands::financial_crud::create_import_run,
            commands::financial_crud::list_import_runs,
            commands::financial_crud::preview_activities_csv,
            commands::financial_crud::import_activities_csv,
            commands::financial_crud::create_lot,
            commands::financial_crud::get_lot,
            commands::financial_crud::upsert_valuation,
            commands::financial_crud::list_valuations_by_account,
            commands::financial_crud::delete_valuation_for_date,
            commands::financial_crud::create_taxonomy,
            commands::financial_crud::get_taxonomy,
            commands::financial_crud::list_taxonomies,
            commands::financial_crud::create_taxonomy_category,
            commands::financial_crud::list_taxonomy_categories,
            commands::financial_crud::assign_asset_to_taxonomy_category,
            commands::financial_crud::list_assignments_for_asset,
            commands::financial_crud::list_assignments_by_taxonomy,
            commands::financial_crud::remove_taxonomy_assignment,
            commands::financial_crud::create_allocation_target,
            commands::financial_crud::get_allocation_target,
            commands::financial_crud::list_allocation_targets,
            commands::financial_crud::archive_allocation_target,
            commands::financial_crud::add_allocation_weight,
            commands::financial_crud::list_allocation_weights,
            commands::financial_crud::add_allocation_constraint,
            commands::financial_crud::list_allocation_constraints,
            // Goose commands (M10)
            commands::goose::start_goose_shadow_analysis,
            commands::goose::cancel_goose_analysis,
            commands::goose::check_goose_health,
            commands::goose::get_goose_diagnostics,
            commands::goose::get_goose_provider_policy,
            commands::goose::create_goose_proposal,
            commands::goose::list_goose_proposals,
            commands::goose::get_goose_proposal,
            commands::goose::accept_goose_proposal,
            commands::goose::reject_goose_proposal,
            // Sentiment / narrative analysis commands
            commands::sentiment::capture_sentiment,
            commands::sentiment::list_sentiment_items,
            commands::sentiment::get_sentiment_item,
            commands::sentiment::get_sentiment_summary,
            commands::sentiment::get_sentiment_asset_digest,
            commands::sentiment::get_local_model_status,
            commands::sentiment::install_local_model,
            commands::sentiment::import_sentiment_url,
            commands::sentiment::import_sentiment_text,
            commands::sentiment::rescore_sentiment_item,
            commands::sentiment::link_sentiment_asset,
            commands::sentiment::unlink_sentiment_asset,
            commands::sentiment::dismiss_sentiment_item,
            commands::sentiment::list_news_feeds,
            commands::sentiment::save_news_feeds,
            commands::sentiment::get_news_provider_status,
        ])
        .run(tauri::generate_context!())
        .expect("failed to launch AlphaForge");
}
