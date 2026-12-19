import type { Permission } from '@/backend/generated/Permission';
import {
  Archive,
  HandCoins,
  Blocks,
  Calculator,
  ScrollText,
  Users,
  ChartColumn,
  ChartNoAxesColumnIncreasing,
  ChartSpline,
  Grid3x3,
  Shapes,
  ShieldCheck,
  Combine,
  Workflow,
  BookCheck,
  GitPullRequestArrow,
  TrendingUpDown,
  FileSpreadsheet,
  Gauge,
  Landmark,
  GraduationCap,
  ListTree,
  LayoutDashboard,
  Network,
  Palette,
  Share2,
  Scale,
  Split,
  SlidersHorizontal,
  Table2,
  Target,
  Wallet,
  CalendarRange,
  Factory,
  HardHat,
  ReceiptText,
  type LucideIcon,
} from 'lucide-react';

export type RoutePath =
  | '/'
  | '/pnl'
  | '/bridge'
  | '/heatmap'
  | '/trends'
  | '/axes'
  | '/controls'
  | '/kpi'
  | '/lines'
  | '/views'
  | '/consolidation'
  | '/analysis'
  | '/versions'
  | '/import'
  | '/pedagogy'
  | '/global-budget'
  | '/investments'
  | '/analytic'
  | '/balance'
  | '/statements'
  | '/statutory'
  | '/ifrs'
  | '/ifrs-statements'
  | '/cgnc-dashboard'
  | '/treasury'
  | '/treasury-plan'
  | '/assets'
  | '/receivables'
  | '/billing'
  | '/structure'
  | '/settings'
  | '/styleguide'
  | '/admin/users'
  | '/admin/audit'
  | '/admin/backups'
  | '/shares';

export interface NavItem {
  key:
    | 'home'
    | 'pnl'
    | 'bridge'
    | 'heatmap'
    | 'trends'
    | 'axes'
    | 'controls'
    | 'consolidation'
    | 'analysis'
    | 'versions'
    | 'import'
    | 'pedagogy'
    | 'globalBudget'
    | 'investments'
    | 'analytic'
    | 'balance'
    | 'statements'
    | 'statutory'
    | 'ifrs'
    | 'ifrsStatements'
    | 'cgncDashboard'
    | 'treasury'
    | 'treasuryPlan'
    | 'assets'
    | 'receivables'
    | 'billing'
    | 'structure'
    | 'settings'
    | 'styleguide'
    | 'kpi'
    | 'lines'
    | 'views'
    | 'share'
    | 'users'
    | 'audit'
    | 'backups';
  to?: RoutePath;
  icon: LucideIcon;
  /** Hidden (not just disabled) without this permission (DESIGN §9). */
  requires?: Permission;
}

export interface NavGroup {
  key: 'steering' | 'data' | 'business' | 'settings' | 'admin';
  items: NavItem[];
}

/** Single navigation definition (sidebar, mobile bar, command palette). */
export const NAV: NavGroup[] = [
  {
    key: 'steering',
    items: [
      { key: 'home', to: '/', icon: LayoutDashboard },
      { key: 'pnl', to: '/pnl', icon: ChartColumn },
      { key: 'bridge', to: '/bridge', icon: ChartNoAxesColumnIncreasing },
      { key: 'heatmap', to: '/heatmap', icon: Grid3x3 },
      { key: 'trends', to: '/trends', icon: ChartSpline },
      { key: 'axes', to: '/axes', icon: Shapes },
      { key: 'analysis', to: '/analysis', icon: TrendingUpDown, requires: 'VIEW_DASHBOARDS' },
      { key: 'consolidation', to: '/consolidation', icon: Combine, requires: 'VIEW_DASHBOARDS' },
      { key: 'balance', to: '/balance', icon: Scale, requires: 'VIEW_DASHBOARDS' },
      { key: 'statements', to: '/statements', icon: Landmark, requires: 'VIEW_DASHBOARDS' },
      { key: 'statutory', to: '/statutory', icon: Workflow, requires: 'VIEW_DASHBOARDS' },
      { key: 'ifrs', to: '/ifrs', icon: BookCheck, requires: 'VIEW_DASHBOARDS' },
      { key: 'ifrsStatements', to: '/ifrs-statements', icon: FileSpreadsheet, requires: 'VIEW_DASHBOARDS' },
      { key: 'cgncDashboard', to: '/cgnc-dashboard', icon: Gauge, requires: 'VIEW_DASHBOARDS' },
      { key: 'treasury', to: '/treasury', icon: Wallet, requires: 'VIEW_DASHBOARDS' },
      { key: 'treasuryPlan', to: '/treasury-plan', icon: CalendarRange, requires: 'VIEW_DASHBOARDS' },
      { key: 'assets', to: '/assets', icon: Factory, requires: 'VIEW_DASHBOARDS' },
      { key: 'receivables', to: '/receivables', icon: HandCoins, requires: 'VIEW_DASHBOARDS' },
      { key: 'kpi', to: '/kpi', icon: Target },
      { key: 'lines', to: '/lines', icon: ListTree },
      { key: 'views', to: '/views', icon: Table2 },
    ],
  },
  {
    key: 'data',
    items: [
      { key: 'import', to: '/import', icon: FileSpreadsheet },
      { key: 'versions', to: '/versions', icon: GitPullRequestArrow, requires: 'VIEW_DASHBOARDS' },
      { key: 'controls', to: '/controls', icon: ShieldCheck },
    ],
  },
  {
    key: 'business',
    items: [
      { key: 'globalBudget', to: '/global-budget', icon: Calculator },
      { key: 'investments', to: '/investments', icon: HardHat },
      { key: 'billing', to: '/billing', icon: ReceiptText, requires: 'VIEW_DASHBOARDS' },
      { key: 'analytic', to: '/analytic', icon: Split },
      { key: 'pedagogy', to: '/pedagogy', icon: GraduationCap },
      { key: 'share', to: '/shares', icon: Share2, requires: 'SHARE_EXPORT' },
    ],
  },
  {
    key: 'settings',
    items: [
      { key: 'structure', to: '/structure', icon: Network },
      { key: 'settings', to: '/settings', icon: SlidersHorizontal },
      { key: 'styleguide', to: '/styleguide', icon: Palette },
    ],
  },
  {
    key: 'admin',
    items: [
      { key: 'users', to: '/admin/users', icon: Users, requires: 'MANAGE_USERS' },
      { key: 'audit', to: '/admin/audit', icon: ScrollText, requires: 'VIEW_AUDIT' },
      { key: 'backups', to: '/admin/backups', icon: Archive, requires: 'MANAGE_STRUCTURE' },
    ],
  },
];

export const BRAND_ICON = Blocks;
