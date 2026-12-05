import type { SettingsData } from '../settings-data';
import { CustomKpisSection } from './custom-kpis-section';
import { KpiGroupsSection } from './kpi-groups-section';
import { KpiTargetsSection } from './kpi-targets-section';

/** Settings › KPI: custom KPIs, account groups, targets and benchmarks. */
export function KpiSettings(data: SettingsData) {
  return (
    <div className="flex flex-col gap-10">
      <CustomKpisSection {...data} />
      <KpiTargetsSection {...data} />
      <KpiGroupsSection {...data} />
    </div>
  );
}
