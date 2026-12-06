import { useQuery } from '@tanstack/react-query';
import { getBackend } from '@/backend';
import type { ShareSettings } from '@/backend/generated/ShareSettings';
import { Field, Select } from '@/components/ui/field';
import { SegmentedControl } from '@/components/ui/segmented-control';
import { useCodeT } from '@/lib/i18n-helpers';
import { rpc } from '@/project/use-project';
import type { ShareChoice } from './use-share-create';

const CHANNELS = ['FILE', 'LAN', 'TUNNEL'] as const;

/** What the channels need: addresses on the local network, the tunnel. */
export function useShareChannels() {
  const network = useQuery({
    queryKey: ['share-network'],
    queryFn: async () => (await getBackend()).shareNetwork(),
  });
  const tunnelBinary = useQuery({
    queryKey: ['share-tunnel-available'],
    queryFn: async () => (await getBackend()).shareTunnelAvailable(),
  });
  const settings = useQuery({
    queryKey: ['share-settings'],
    queryFn: () => rpc<ShareSettings>({ cmd: 'shareSettings' }),
  });
  const addresses = network.data?.addresses ?? [];
  // Why the Internet channel is unavailable, if it is.
  const tunnelBlock: 'desktop' | 'disabled' | null = !tunnelBinary.data
    ? 'desktop'
    : !settings.data?.tunnelEnabled
      ? 'disabled'
      : null;
  return { addresses, tunnelBlock };
}

interface Props {
  channel: ShareChoice;
  onChannel: (c: ShareChoice) => void;
  address: string;
  onAddress: (a: string) => void;
  addresses: string[];
  tunnelBlock: 'desktop' | 'disabled' | null;
}

/** Choice of the channel (file, Wi-Fi, Internet) and of the address. */
export function ShareChannelField({ channel, onChannel, address, onAddress, addresses, tunnelBlock }: Props) {
  const { t, tc } = useCodeT();
  const hint =
    channel !== 'TUNNEL' && addresses.length === 0
      ? t('share.lan.unavailable')
      : channel === 'TUNNEL' && tunnelBlock
        ? tc(`share.tunnel.${tunnelBlock}`)
        : tc(`share.channelHint.${channel}`);
  return (
    <div className="flex flex-col gap-2">
      <p className="text-small font-medium text-text">{t('share.fields.channel')}</p>
      <SegmentedControl
        label={t('share.fields.channel')}
        value={channel}
        onChange={onChannel}
        testId="share-channel"
        options={CHANNELS.map((v) => ({
          value: v,
          label: tc(`share.channel.${v}`),
          disabled: (v === 'LAN' && addresses.length === 0) || (v === 'TUNNEL' && tunnelBlock !== null),
        }))}
      />
      <p className="text-caption text-text-3" data-testid="share-channel-hint">
        {hint}
      </p>
      {channel !== 'TUNNEL' && tunnelBlock === 'disabled' ? (
        <p className="text-caption text-text-3" data-testid="share-tunnel-off">
          {t('share.tunnel.disabled')}
        </p>
      ) : null}
      {channel === 'LAN' && addresses.length > 1 ? (
        <Field label={t('share.fields.address')}>
          {({ id }) => (
            <Select
              id={id}
              value={address}
              onChange={(e) => onAddress(e.target.value)}
              data-testid="share-address"
            >
              {addresses.map((a) => (
                <option key={a} value={a}>
                  {a}
                </option>
              ))}
            </Select>
          )}
        </Field>
      ) : null}
    </div>
  );
}
