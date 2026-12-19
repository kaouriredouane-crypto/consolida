import {
  createHashHistory,
  createRootRoute,
  createRoute,
  createRouter,
  Outlet,
} from '@tanstack/react-router';
import { AppShell } from '@/components/layout/app-shell';
import { AuditPage } from '@/features/admin/audit-page';
import { SharesPage } from '@/features/share/shares-page';
import { BackupsPage } from '@/features/admin/backups-page';
import { UsersPage } from '@/features/admin/users-page';
import { ProjectGate } from '@/features/auth/project-gate';
import { ImportPage } from '@/features/import/import-page';
import { AnalyticPage } from '@/features/analytic/analytic-page';
import { BalancePage } from '@/features/balance/balance-page';
import { StatementsPage } from '@/features/statements/statements-page';
import { IfrsPage } from '@/features/ifrs/ifrs-page';
import { IfrsStatementsPage } from '@/features/ifrs-statements/ifrs-statements-page';
import { StatutoryPage } from '@/features/statutory/statutory-page';
import { CgncDashboardPage } from '@/features/cgnc-dashboard/cgnc-dashboard-page';
import { GlobalBudgetPage } from '@/features/global-budget/global-budget-page';
import { PedagogyPage } from '@/features/pedagogy/pedagogy-page';
import { AnalysisPage } from '@/features/analysis/analysis-page';
import { AxesPage } from '@/features/axes/axes-page';
import { BridgePage } from '@/features/bridge/bridge-page';
import { ControlsPage } from '@/features/controls/controls-page';
import { KpisPage } from '@/features/kpis/kpis-page';
import { LinesPage } from '@/features/lines/lines-page';
import { ViewsPage } from '@/features/views/views-page';
import { HeatmapPage } from '@/features/heatmap/heatmap-page';
import { TrendsPage } from '@/features/trends/trends-page';
import { ConsolidationPage } from '@/features/consolidation/consolidation-page';
import { VersionsWorkflowPage } from '@/features/versions/versions-page';
import { PnlPage } from '@/features/pnl/pnl-page';
import {
  AccountsPage,
  AllocationPage,
  AxesPage as AxesSettingsPage,
  KpiSettingsPage,
  DriversPage,
  HoldingPage,
  IntercompanyPage,
  MappingPage,
  RatesPage,
  SharingPage,
  ThresholdsPage,
  VersionsPage,
} from '@/features/settings/routes';
import { SettingsLayout } from '@/features/settings/settings-layout';
import { StructurePage } from '@/features/structure/structure-page';
import { StyleguidePage } from '@/features/styleguide/styleguide-page';
import { SummaryPage } from '@/features/summary/summary-page';
import { TreasuryPage } from '@/features/treasury/treasury-page';
import { TreasuryPlanPage } from '@/features/treasury-plan/plan-page';
import { AssetsPage } from '@/features/assets/assets-page';
import { ReceivablesPage } from '@/features/receivables/receivables-page';
import { BillingPage } from '@/features/billing/billing-page';
import { InvestmentsPage } from '@/features/investments/investments-page';
import { fromSearch, useFilters } from '@/stores/filters';

const rootRoute = createRootRoute({
  component: () => (
    <ProjectGate>
      <AppShell>
        <Outlet />
      </AppShell>
    </ProjectGate>
  ),
});

const getParentRoute = () => rootRoute;
const settingsRoute = createRoute({ getParentRoute, path: '/settings', component: SettingsLayout });
const inSettings = () => settingsRoute;
const settingsRoutes = [
  createRoute({ getParentRoute: inSettings, path: '/', component: HoldingPage }),
  createRoute({ getParentRoute: inSettings, path: '/versions', component: VersionsPage }),
  createRoute({ getParentRoute: inSettings, path: '/accounts', component: AccountsPage }),
  createRoute({ getParentRoute: inSettings, path: '/mapping', component: MappingPage }),
  createRoute({ getParentRoute: inSettings, path: '/rates', component: RatesPage }),
  createRoute({ getParentRoute: inSettings, path: '/drivers', component: DriversPage }),
  createRoute({ getParentRoute: inSettings, path: '/thresholds', component: ThresholdsPage }),
  createRoute({ getParentRoute: inSettings, path: '/allocation', component: AllocationPage }),
  createRoute({ getParentRoute: inSettings, path: '/intercompany', component: IntercompanyPage }),
  createRoute({ getParentRoute: inSettings, path: '/axes', component: AxesSettingsPage }),
  createRoute({ getParentRoute: inSettings, path: '/kpi', component: KpiSettingsPage }),
  createRoute({ getParentRoute: inSettings, path: '/sharing', component: SharingPage }),
] as const;
const routes = [
  createRoute({ getParentRoute, path: '/', component: SummaryPage }),
  createRoute({ getParentRoute, path: '/pnl', component: PnlPage }),
  createRoute({ getParentRoute, path: '/bridge', component: BridgePage }),
  createRoute({ getParentRoute, path: '/heatmap', component: HeatmapPage }),
  createRoute({ getParentRoute, path: '/trends', component: TrendsPage }),
  createRoute({ getParentRoute, path: '/axes', component: AxesPage }),
  createRoute({ getParentRoute, path: '/controls', component: ControlsPage }),
  createRoute({ getParentRoute, path: '/kpi', component: KpisPage }),
  createRoute({ getParentRoute, path: '/lines', component: LinesPage }),
  createRoute({ getParentRoute, path: '/views', component: ViewsPage }),
  createRoute({ getParentRoute, path: '/consolidation', component: ConsolidationPage }),
  createRoute({ getParentRoute, path: '/analysis', component: AnalysisPage }),
  createRoute({ getParentRoute, path: '/versions', component: VersionsWorkflowPage }),
  createRoute({ getParentRoute, path: '/import', component: ImportPage }),
  createRoute({ getParentRoute, path: '/global-budget', component: GlobalBudgetPage }),
  createRoute({ getParentRoute, path: '/investments', component: InvestmentsPage }),
  createRoute({ getParentRoute, path: '/analytic', component: AnalyticPage }),
  createRoute({ getParentRoute, path: '/balance', component: BalancePage }),
  createRoute({ getParentRoute, path: '/statements', component: StatementsPage }),
  createRoute({ getParentRoute, path: '/statutory', component: StatutoryPage }),
  createRoute({ getParentRoute, path: '/ifrs', component: IfrsPage }),
  createRoute({ getParentRoute, path: '/ifrs-statements', component: IfrsStatementsPage }),
  createRoute({ getParentRoute, path: '/cgnc-dashboard', component: CgncDashboardPage }),
  createRoute({ getParentRoute, path: '/treasury', component: TreasuryPage }),
  createRoute({ getParentRoute, path: '/treasury-plan', component: TreasuryPlanPage }),
  createRoute({ getParentRoute, path: '/assets', component: AssetsPage }),
  createRoute({ getParentRoute, path: '/receivables', component: ReceivablesPage }),
  createRoute({ getParentRoute, path: '/billing', component: BillingPage }),
  createRoute({ getParentRoute, path: '/pedagogy', component: PedagogyPage }),
  createRoute({ getParentRoute, path: '/structure', component: StructurePage }),
  createRoute({ getParentRoute, path: '/styleguide', component: StyleguidePage }),
  createRoute({ getParentRoute, path: '/admin/users', component: UsersPage }),
  createRoute({ getParentRoute, path: '/admin/audit', component: AuditPage }),
  createRoute({ getParentRoute, path: '/admin/backups', component: BackupsPage }),
  createRoute({ getParentRoute, path: '/shares', component: SharesPage }),
  settingsRoute.addChildren(settingsRoutes),
] as const;

// Hash history: identical behaviour in Tauri, in the browser and in the
// single-file mock-up opened from disk.
export const router = createRouter({
  routeTree: rootRoute.addChildren(routes),
  history: createHashHistory(),
  scrollRestoration: true,
});

// The common filters start from the address (EX-D00: a shared link
// reopens the same view).
useFilters.setState(fromSearch(router.state.location.search as Record<string, unknown>));

// An address typed or pasted while the app is open, or back / forward:
// the filters follow it. In-app links use the history API and fire neither
// `popstate` nor `hashchange`, so they keep the current filters.
if (typeof window !== 'undefined') {
  const follow = (url: string) => {
    const query = new URL(url).hash.split('?')[1] ?? '';
    useFilters.setState(fromSearch(Object.fromEntries(new URLSearchParams(query))));
  };
  // `popstate` comes first, before the router rewrites the address from
  // the store; `hashchange` carries the address that was opened.
  window.addEventListener('popstate', () => follow(window.location.href));
  window.addEventListener('hashchange', (e) => follow(e.newURL));
}

declare module '@tanstack/react-router' {
  interface Register {
    router: typeof router;
  }
}
