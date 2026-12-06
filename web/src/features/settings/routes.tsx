import type { ComponentType } from 'react';
import { AccountsSection } from './accounts-section';
import { AllocationSection } from './allocation-section';
import { AxesSection } from './axes-section';
import { DriversSection } from './drivers-section';
import { HoldingSection } from './holding-section';
import { IntercompanySection } from './intercompany-section';
import { KpiSettings } from './kpi/kpi-settings';
import { MappingSection } from './mapping-section';
import { RatesSection } from './rates-section';
export { SharingSection as SharingPage } from './sharing-section';
import { SettingsFrame, type SettingsData } from './settings-data';
import { ThresholdsSection } from './thresholds-section';
import { VersionsSection } from './versions-section';

/** A section page, loaded through the shared skeleton and error states. */
function page(Section: ComponentType<SettingsData>) {
  return function SettingsSectionPage() {
    return <SettingsFrame>{(data) => <Section {...data} />}</SettingsFrame>;
  };
}

export const HoldingPage = page(({ view, canEdit }) => (
  <HoldingSection key={JSON.stringify(view.holding)} holding={view.holding} canEdit={canEdit} />
));
export const AccountsPage = page(AccountsSection);
export const MappingPage = page(MappingSection);
export const RatesPage = page(RatesSection);
export const DriversPage = page(DriversSection);
export const ThresholdsPage = page(ThresholdsSection);
export const AllocationPage = page(AllocationSection);
export const IntercompanyPage = page(IntercompanySection);
export const AxesPage = page(AxesSection);
export const VersionsPage = page(VersionsSection);
export const KpiSettingsPage = page(KpiSettings);
