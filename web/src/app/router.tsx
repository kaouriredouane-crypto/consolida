import {
  createHashHistory,
  createRootRoute,
  createRoute,
  createRouter,
  Outlet,
} from '@tanstack/react-router';
import { AppShell } from '@/components/layout/app-shell';
import { AuditPage } from '@/features/admin/audit-page';
import { BackupsPage } from '@/features/admin/backups-page';
import { UsersPage } from '@/features/admin/users-page';
import { ProjectGate } from '@/features/auth/project-gate';
import { ImportPage } from '@/features/import/import-page';
import { PedagogyPage } from '@/features/pedagogy/pedagogy-page';
import { PnlPage } from '@/features/pnl/pnl-page';
import { StructurePage } from '@/features/structure/structure-page';
import { StyleguidePage } from '@/features/styleguide/styleguide-page';
import { SummaryPage } from '@/features/summary/summary-page';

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
const routes = [
  createRoute({ getParentRoute, path: '/', component: SummaryPage }),
  createRoute({ getParentRoute, path: '/pnl', component: PnlPage }),
  createRoute({ getParentRoute, path: '/import', component: ImportPage }),
  createRoute({ getParentRoute, path: '/pedagogy', component: PedagogyPage }),
  createRoute({ getParentRoute, path: '/structure', component: StructurePage }),
  createRoute({ getParentRoute, path: '/styleguide', component: StyleguidePage }),
  createRoute({ getParentRoute, path: '/admin/users', component: UsersPage }),
  createRoute({ getParentRoute, path: '/admin/audit', component: AuditPage }),
  createRoute({ getParentRoute, path: '/admin/backups', component: BackupsPage }),
] as const;

// Hash history: identical behaviour in Tauri, in the browser and in the
// single-file mock-up opened from disk.
export const router = createRouter({
  routeTree: rootRoute.addChildren(routes),
  history: createHashHistory(),
  scrollRestoration: true,
});

declare module '@tanstack/react-router' {
  interface Register {
    router: typeof router;
  }
}
