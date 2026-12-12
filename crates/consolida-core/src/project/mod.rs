//! The project file: security, users, structure and audit (phase 1).

pub mod data;
mod demo_assets;
mod demo_ifrs;
mod demo_positions;
pub mod demo_project;
mod demo_receivables;
pub mod memory;
pub mod model;
pub mod repository;
pub mod rpc;
pub mod service;
pub mod settings;
pub mod time;
pub mod workflow;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod settings_tests;

#[cfg(test)]
mod assets_tests;
#[cfg(test)]
mod balance_tests;
#[cfg(test)]
mod billing_tests;
#[cfg(test)]
mod dashboard_cgnc_tests;
#[cfg(test)]
mod ifrs_flows_tests;
#[cfg(test)]
mod ifrs_impairment_tests;
#[cfg(test)]
mod ifrs_statements_tests;
#[cfg(test)]
mod ifrs_tests;
#[cfg(test)]
mod import_tests;
#[cfg(test)]
mod investment_tests;
#[cfg(test)]
mod positions_tests;
#[cfg(test)]
mod receivables_tests;
#[cfg(test)]
mod statements_tests;
#[cfg(test)]
mod statutory_tests;
#[cfg(test)]
mod treasury_plan_tests;
#[cfg(test)]
mod treasury_tests;

#[cfg(test)]
mod access_tests;
#[cfg(test)]
mod analytic_tests;
#[cfg(test)]
mod consolidation_tests;
#[cfg(test)]
mod dashboard_tests;
#[cfg(test)]
mod export_tests;
#[cfg(test)]
mod global_budget_tests;
#[cfg(test)]
mod kpi_editor_tests;
#[cfg(test)]
mod pedagogy_bridge_tests;
#[cfg(test)]
mod pedagogy_edit_tests;
#[cfg(test)]
mod pedagogy_tests;
#[cfg(test)]
mod share_tests;
#[cfg(test)]
mod workflow_tests;
