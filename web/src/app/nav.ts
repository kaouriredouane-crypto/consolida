import {
  Blocks,
  ChartColumn,
  FileSpreadsheet,
  GraduationCap,
  LayoutDashboard,
  Network,
  Palette,
  Share2,
  Target,
  type LucideIcon,
} from 'lucide-react';

export type RoutePath = '/' | '/pnl' | '/import' | '/pedagogy' | '/structure' | '/styleguide';

export interface NavItem {
  key: 'home' | 'pnl' | 'import' | 'pedagogy' | 'structure' | 'styleguide' | 'kpi' | 'share';
  to?: RoutePath;
  icon: LucideIcon;
}

export interface NavGroup {
  key: 'steering' | 'data' | 'business' | 'settings';
  items: NavItem[];
}

/** Single navigation definition (sidebar, mobile bar, command palette). */
export const NAV: NavGroup[] = [
  {
    key: 'steering',
    items: [
      { key: 'home', to: '/', icon: LayoutDashboard },
      { key: 'pnl', to: '/pnl', icon: ChartColumn },
      { key: 'kpi', icon: Target },
    ],
  },
  { key: 'data', items: [{ key: 'import', to: '/import', icon: FileSpreadsheet }] },
  {
    key: 'business',
    items: [
      { key: 'pedagogy', to: '/pedagogy', icon: GraduationCap },
      { key: 'share', icon: Share2 },
    ],
  },
  {
    key: 'settings',
    items: [
      { key: 'structure', to: '/structure', icon: Network },
      { key: 'styleguide', to: '/styleguide', icon: Palette },
    ],
  },
];

export const BRAND_ICON = Blocks;
