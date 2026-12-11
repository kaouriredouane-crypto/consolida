//! IFRS restatements (v1.9.1): proposals of a version and a closing month,
//! and their validation or rejection by a group role (catalog
//! `ifrs_decision`, key `version|entity|standard`). A decision holds while
//! the lines of the proposal are unchanged (same digest).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::balance_ops::{BalanceEntity, BalanceWarning};
use super::ifrs_impairment_ops::{tests as impairment_tests, Scope};
use super::settings_ops::err_internal;
use super::statements_ops::{balance_req, StatementsRequest};
use super::{err, store, ProjectService, ServiceResult};
use crate::ifrs::impairment::Test as ImpairmentTest;
use crate::ifrs::{self, Employee, Lease, LeaseFigures, Proposal, Settings, Standard};
use crate::project::time::iso8601;
use crate::security::permissions::{access, allowed, Access, Permission, Target};

const DECISIONS: &str = "ifrs_decision";
const MAX_REASON: usize = 500;

/// Status of a proposal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum IfrsStatus {
    Proposed,
    Validated,
    Rejected,
}

/// What the reviewer does with a proposal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum IfrsAction {
    Validate,
    Reject,
    /// Back to « proposed ».
    Reset,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Decision {
    version: String,
    entity: String,
    standard: Standard,
    status: IfrsStatus,
    fingerprint: String,
    reason: String,
    user: String,
    at: String,
    /// IAS 36 (v2.1.0): impairment validated (group share) and the closing
    /// month it was validated at, carried to the later closings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    impairment: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    closing: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct IfrsDecideRequest {
    pub version: String,
    pub period: Option<String>,
    pub entity: String,
    pub standard: Standard,
    /// Digest of the proposal the reviewer saw.
    pub fingerprint: String,
    pub action: IfrsAction,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct IfrsItem {
    pub proposal: Proposal,
    pub status: IfrsStatus,
    /// A decision was taken on lines that have changed since.
    pub changed: bool,
    pub reason: Option<String>,
    pub decided_by: Option<String>,
    pub decided_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct IfrsTotals {
    pub proposed: u32,
    pub validated: u32,
    pub rejected: u32,
    /// Effects of the validated restatements.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub validated_equity: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub validated_result: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub validated_oci: i64,
    /// Effect on the result of the proposals still to review.
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub pending_result: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct LeaseRow {
    pub lease: Lease,
    /// Figures of the fiscal year (none when the contract is invalid).
    pub figures: Option<LeaseFigures>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct StaffCount {
    pub entity: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct IfrsView {
    pub version: String,
    pub period: Option<String>,
    pub periods: Vec<String>,
    pub currency: String,
    /// Version and month of the opening balances, when found.
    pub opening_version: Option<String>,
    pub opening_period: Option<String>,
    pub items: Vec<IfrsItem>,
    pub totals: IfrsTotals,
    pub leases: Vec<LeaseRow>,
    /// The census, only for the roles that may see salaries.
    pub employees: Vec<Employee>,
    pub staff: Vec<StaffCount>,
    pub settings: Settings,
    pub entities: Vec<BalanceEntity>,
    /// Entities whose contracts the user may edit.
    pub lease_entities: Vec<String>,
    /// IAS 36 tests of the goodwill, one per subsidiary.
    pub impairments: Vec<ImpairmentTest>,
    pub can_decide: bool,
    pub can_edit_staff: bool,
    pub can_edit_settings: bool,
    pub locked: bool,
    pub warnings: Vec<BalanceWarning>,
}

/// Proposals and what they were computed from.
struct Computed {
    proposals: Vec<Proposal>,
    impairments: Vec<ImpairmentTest>,
    decisions: BTreeMap<(String, Standard), Decision>,
    period: Option<String>,
    periods: Vec<String>,
    currency: String,
    entities: Vec<String>,
    opening_version: Option<String>,
    opening_period: Option<String>,
    fiscal_start: String,
    locked: bool,
}

fn decision_key(version: &str, entity: &str, s: Standard) -> String {
    format!("{version}|{entity}|{}", s.code())
}

fn status_of(p: &Proposal, d: Option<&Decision>) -> (IfrsStatus, bool) {
    match d {
        Some(d) if d.fingerprint == p.fingerprint => (d.status, false),
        Some(_) => (IfrsStatus::Proposed, true),
        None => (IfrsStatus::Proposed, false),
    }
}

impl ProjectService {
    fn decisions(&self, version: &str) -> ServiceResult<BTreeMap<(String, Standard), Decision>> {
        Ok(self
            .repo
            .catalog(DECISIONS)
            .map_err(store)?
            .iter()
            .filter_map(|j| serde_json::from_str::<Decision>(j).ok())
            .filter(|d| d.version == version)
            .map(|d| ((d.entity.clone(), d.standard), d))
            .collect())
    }

    /// IAS 36 §124: per subsidiary, the largest impairment validated on an
    /// actual version at a closing before `closing` (this version's own
    /// earlier closing included), and the largest one validated before
    /// `fiscal_start` (previous fiscal years).
    fn carried_impairments(
        &self,
        closing: &str,
        fiscal_start: &str,
        actuals: &BTreeSet<String>,
    ) -> ServiceResult<BTreeMap<String, (i64, i64)>> {
        let mut carried: BTreeMap<String, (i64, i64)> = BTreeMap::new();
        for d in self
            .repo
            .catalog(DECISIONS)
            .map_err(store)?
            .iter()
            .filter_map(|j| serde_json::from_str::<Decision>(j).ok())
            .filter(|d| {
                d.standard == Standard::Ias36
                    && d.status == IfrsStatus::Validated
                    && actuals.contains(&d.version)
            })
        {
            let (Some(cents), Some(at)) = (d.impairment, d.closing.as_deref()) else {
                continue;
            };
            if at >= closing {
                continue;
            }
            let c = carried.entry(d.entity.clone()).or_default();
            c.0 = c.0.max(cents);
            if at < fiscal_start {
                c.1 = c.1.max(cents);
            }
        }
        Ok(carried)
    }

    fn ifrs_compute(&mut self, req: &StatementsRequest, now_ms: i64) -> ServiceResult<Computed> {
        let settings = self.load_settings()?;
        let version = settings
            .versions
            .iter()
            .find(|v| v.code == req.version)
            .cloned()
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
        let plan = self.plan(req, now_ms)?;
        let fiscal_start = self.fiscal_start_of(&plan.current, version.fiscal_year)?;
        let opening = match &plan.compare {
            Some(c) => Some(self.gather(&balance_req(&c.code, plan.sheet_period.clone()), now_ms)?),
            None => None,
        };
        let entities: Vec<String> = plan.current.entities.iter().map(|e| e.code.clone()).collect();
        let leases: Vec<Lease> = self
            .leases()?
            .into_iter()
            .filter(|l| entities.contains(&l.entity))
            .collect();
        let staff: Vec<Employee> = self
            .employees()?
            .into_iter()
            .filter(|e| entities.contains(&e.entity))
            .collect();
        let ifrs_settings = self.ifrs_settings()?;
        let mut decisions = self.decisions(&version.code)?;
        let actuals: BTreeSet<String> = settings
            .versions
            .iter()
            .filter(|v| v.kind == "REALISE")
            .map(|v| v.code.clone())
            .collect();
        let carried = match plan.current.period.as_deref() {
            Some(closing) => self.carried_impairments(closing, &fiscal_start, &actuals)?,
            None => BTreeMap::new(),
        };
        let transition = match &plan.compare {
            Some(c) => self.fiscal_start_of(&plan.current, c.fiscal_year)?,
            None => fiscal_start.clone(),
        };
        let impairments = match plan.current.period.as_deref() {
            None => Vec::new(),
            Some(closing) => impairment_tests(
                &Scope {
                    entities: &entities,
                    entries: &plan.current.entries,
                    closing,
                    fiscal_start: &fiscal_start,
                    transition: &transition,
                    carried: &carried,
                },
                &self.participations()?,
                &ifrs_settings,
            )?,
        };
        let mut proposals = match plan.current.period.as_deref() {
            None => Vec::new(),
            Some(closing) => {
                let run = |rejected: &BTreeSet<(String, Standard)>| {
                    ifrs::propose(&ifrs::Input {
                        entities: &entities,
                        fiscal_start: &fiscal_start,
                        closing,
                        closing_entries: &plan.current.entries,
                        opening_entries: opening.as_ref().map(|g| g.entries.as_slice()),
                        leases: &leases,
                        employees: &staff,
                        settings: &ifrs_settings,
                        rejected,
                    })
                    .map_err(|e| err("INVALID_INPUT", e.key()))
                };
                let first = run(&BTreeSet::new())?;
                let rejected: BTreeSet<(String, Standard)> = first
                    .iter()
                    .filter(|p| p.standard != Standard::Ias12)
                    .filter(|p| {
                        let d = decisions.get(&(p.entity.clone(), p.standard));
                        status_of(p, d).0 == IfrsStatus::Rejected
                    })
                    .map(|p| (p.entity.clone(), p.standard))
                    .collect();
                if rejected.is_empty() {
                    first
                } else {
                    run(&rejected)?
                }
            }
        };
        let carried_proposals = Self::impairment_proposals(&impairments);
        // Nothing new beyond the carried impairment: applied without a new
        // decision, as it can never be reversed (IAS 36 §124).
        for (t, p) in impairments
            .iter()
            .filter(|t| t.impairment > 0)
            .zip(&carried_proposals)
            .filter(|(t, _)| t.only_carried())
        {
            decisions.insert(
                (p.entity.clone(), Standard::Ias36),
                Decision {
                    version: version.code.clone(),
                    entity: t.entity.clone(),
                    standard: Standard::Ias36,
                    status: IfrsStatus::Validated,
                    fingerprint: p.fingerprint.clone(),
                    reason: "IAS 36 §124".into(),
                    user: String::new(),
                    at: String::new(),
                    impairment: None,
                    closing: None,
                },
            );
        }
        proposals.extend(carried_proposals);
        Ok(Computed {
            proposals,
            impairments,
            decisions,
            period: plan.current.period.clone(),
            periods: plan.current.periods.clone(),
            currency: plan.current.currency.clone(),
            entities,
            opening_version: plan.compare.as_ref().map(|c| c.code.clone()),
            opening_period: opening.as_ref().and(plan.sheet_period.clone()),
            fiscal_start,
            locked: version.locked,
        })
    }

    /// The IFRS restatements proposed for a version and a closing month.
    pub fn ifrs(&mut self, req: StatementsRequest, now_ms: i64) -> ServiceResult<IfrsView> {
        let user = self.guard(now_ms, false)?;
        if access(user.role, Permission::ViewDashboards) == Access::Denied {
            return Err(err("FORBIDDEN", "errors.forbidden"));
        }
        let c = self.ifrs_compute(&req, now_ms)?;
        let mut totals = IfrsTotals::default();
        let items: Vec<IfrsItem> = c
            .proposals
            .iter()
            .map(|p| {
                let d = c.decisions.get(&(p.entity.clone(), p.standard));
                let (status, changed) = status_of(p, d);
                match status {
                    IfrsStatus::Proposed => {
                        totals.proposed += 1;
                        totals.pending_result += p.result;
                    }
                    IfrsStatus::Validated => {
                        totals.validated += 1;
                        totals.validated_equity += p.equity_opening;
                        totals.validated_result += p.result;
                        totals.validated_oci += p.oci;
                    }
                    IfrsStatus::Rejected => totals.rejected += 1,
                }
                let kept = d.filter(|_| !changed);
                IfrsItem {
                    proposal: p.clone(),
                    status,
                    changed,
                    reason: kept.map(|d| d.reason.clone()).filter(|r| !r.is_empty()),
                    decided_by: kept.map(|d| d.user.clone()),
                    decided_at: kept.map(|d| d.at.clone()),
                }
            })
            .collect();
        let start = ifrs_month(&c.fiscal_start);
        let close = c.period.as_deref().and_then(ifrs_month);
        let leases = self
            .leases()?
            .into_iter()
            .filter(|l| c.entities.contains(&l.entity))
            .map(|lease| {
                let figures = match (start, close) {
                    (Some(s), Some(e)) => ifrs::figures(&lease, s, e).ok(),
                    _ => None,
                };
                LeaseRow { lease, figures }
            })
            .collect();
        let census: Vec<Employee> = self
            .employees()?
            .into_iter()
            .filter(|e| c.entities.contains(&e.entity))
            .collect();
        let can_edit_staff = allowed(user.role, &user.scope, Permission::ViewSalaries, Target::Global);
        let mut counts: BTreeMap<String, u32> = BTreeMap::new();
        for e in &census {
            *counts.entry(e.entity.clone()).or_insert(0) += 1;
        }
        let staff = counts
            .into_iter()
            .map(|(entity, count)| StaffCount { entity, count })
            .collect();
        let names = self.repo.entities().map_err(store)?;
        let entities: Vec<BalanceEntity> = names
            .iter()
            .filter(|e| c.entities.contains(&e.code))
            .map(|e| BalanceEntity {
                code: e.code.clone(),
                name: e.name.clone(),
                currency: e.currency.clone(),
                positions_period: None,
            })
            .collect();
        let lease_entities = c
            .entities
            .iter()
            .filter(|e| allowed(user.role, &user.scope, Permission::EditData, Target::Entity(e)))
            .cloned()
            .collect();
        let mut warnings = Vec::new();
        if c.opening_period.is_none() {
            warnings.push(BalanceWarning {
                key: "noOpening".into(),
                value: req.version.clone(),
            });
        }
        for p in c.proposals.iter().filter(|p| p.basis == ifrs::Basis::Estimate) {
            warnings.push(BalanceWarning {
                key: if p.standard == Standard::Ias36 {
                    "impairmentEstimate".into()
                } else {
                    "leaseEstimate".into()
                },
                value: p.entity.clone(),
            });
        }
        for t in c.impairments.iter().filter(|t| t.excess > 0) {
            warnings.push(BalanceWarning {
                key: "impairmentExcess".into(),
                value: t.entity.clone(),
            });
        }
        Ok(IfrsView {
            version: req.version,
            period: c.period,
            periods: c.periods,
            currency: c.currency,
            opening_version: c.opening_version,
            opening_period: c.opening_period,
            items,
            totals,
            leases,
            employees: if can_edit_staff { census } else { Vec::new() },
            staff,
            settings: self.ifrs_settings()?,
            entities,
            lease_entities,
            can_decide: allowed(
                user.role,
                &user.scope,
                Permission::ValidateVersion,
                Target::Global,
            ),
            can_edit_staff,
            can_edit_settings: allowed(
                user.role,
                &user.scope,
                Permission::ManageStructure,
                Target::Global,
            ),
            impairments: c.impairments,
            locked: c.locked,
            warnings,
        })
    }

    /// Validates, rejects or resets a proposal (group roles, journaled).
    pub fn ifrs_decide(&mut self, req: IfrsDecideRequest, now_ms: i64) -> ServiceResult<()> {
        let user = self.require(now_ms, Permission::ValidateVersion, Target::Global)?;
        let reason = req.reason.trim().to_owned();
        if req.action == IfrsAction::Reject && reason.is_empty() {
            return Err(err("INVALID_INPUT", "ifrs.errors.reason"));
        }
        if reason.chars().count() > MAX_REASON {
            return Err(err("INVALID_INPUT", "ifrs.errors.reasonLength"));
        }
        let c = self.ifrs_compute(
            &StatementsRequest {
                version: req.version.clone(),
                period: req.period.clone(),
                compare: None,
            },
            now_ms,
        )?;
        if c.locked {
            let _ = self.audit(
                now_ms,
                "DENIED_LOCKED",
                "version",
                &req.version,
                None::<&()>,
                None::<&()>,
            );
            return Err(err("INVALID_INPUT", "import.errors.locked"));
        }
        let proposal = c
            .proposals
            .iter()
            .find(|p| p.entity == req.entity && p.standard == req.standard)
            .ok_or_else(|| err("NOT_FOUND", "errors.notFound"))?;
        if proposal.fingerprint != req.fingerprint {
            return Err(err("INVALID_INPUT", "ifrs.errors.stale"));
        }
        let k = decision_key(&req.version, &req.entity, req.standard);
        let before = c.decisions.get(&(req.entity.clone(), req.standard)).cloned();
        let after = match req.action {
            IfrsAction::Reset => None,
            IfrsAction::Validate | IfrsAction::Reject => Some(Decision {
                version: req.version.clone(),
                entity: req.entity.clone(),
                standard: req.standard,
                status: if req.action == IfrsAction::Validate {
                    IfrsStatus::Validated
                } else {
                    IfrsStatus::Rejected
                },
                fingerprint: proposal.fingerprint.clone(),
                reason,
                user: user.login.clone(),
                at: iso8601(now_ms),
                impairment: (req.standard == Standard::Ias36).then(|| {
                    crate::ifrs::impairment::amount(&proposal.lines)
                        + crate::ifrs::impairment::opening(&proposal.lines)
                }),
                closing: c.period.clone(),
            }),
        };
        match &after {
            Some(d) => {
                let json = serde_json::to_string(d).map_err(|e| err_internal(&e))?;
                self.repo.put_catalog(DECISIONS, &k, 0, &json).map_err(store)?;
            }
            None => {
                if before.is_some() {
                    self.repo.delete_catalog(DECISIONS, &k).map_err(store)?;
                }
            }
        }
        self.audit(
            now_ms,
            "IFRS_DECISION",
            DECISIONS,
            &k,
            before.as_ref(),
            after.as_ref(),
        )
    }
}

fn ifrs_month(s: &str) -> Option<(i32, u32)> {
    let y = s.get(0..4)?.parse().ok()?;
    let m = s.get(5..7)?.parse().ok()?;
    (1..=12).contains(&m).then_some((y, m))
}

/// Restatements retained in the IFRS statements (v1.9.2), with the counts
/// of the proposals by status.
pub(super) struct Retained {
    pub restatements: Vec<crate::ifrs_statements::Restatement>,
    pub validated: u32,
    pub pending: u32,
    pub rejected: u32,
    pub pending_result: i64,
    /// Entities whose validated deferred tax also covers proposals still
    /// pending (and so left out of the statements).
    pub tax_on_pending: Vec<String>,
}

impl ProjectService {
    /// Validated restatements of a version at a closing; with `simulate`,
    /// the pending proposals too.
    pub(super) fn ifrs_retained(
        &mut self,
        req: &StatementsRequest,
        simulate: bool,
        now_ms: i64,
    ) -> ServiceResult<Retained> {
        let c = self.ifrs_compute(req, now_ms)?;
        let mut out = Retained {
            restatements: Vec::new(),
            validated: 0,
            pending: 0,
            rejected: 0,
            pending_result: 0,
            tax_on_pending: Vec::new(),
        };
        let mut pending_entities = BTreeSet::new();
        let mut taxed = BTreeSet::new();
        for p in &c.proposals {
            let (status, _) = status_of(p, c.decisions.get(&(p.entity.clone(), p.standard)));
            let keep = match status {
                IfrsStatus::Validated => {
                    out.validated += 1;
                    if p.standard == Standard::Ias12 {
                        taxed.insert(p.entity.clone());
                    }
                    true
                }
                IfrsStatus::Proposed => {
                    out.pending += 1;
                    out.pending_result += p.result;
                    if p.standard != Standard::Ias12 {
                        pending_entities.insert(p.entity.clone());
                    }
                    simulate
                }
                IfrsStatus::Rejected => {
                    out.rejected += 1;
                    false
                }
            };
            if keep {
                out.restatements.push(crate::ifrs_statements::Restatement {
                    entity: p.entity.clone(),
                    standard: p.standard,
                    lines: p.lines.clone(),
                });
            }
        }
        if !simulate {
            out.tax_on_pending = taxed.intersection(&pending_entities).cloned().collect();
        }
        Ok(out)
    }
}
