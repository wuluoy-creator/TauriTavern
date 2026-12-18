import { useLayoutEffect, useRef, useState } from 'react';

import type { SettingsDraft, SettingsTranslate } from './SettingsContract';
import { SettingRow, SettingsSection, ToggleSwitch } from './SettingsComponents';
import { requestProxySummary } from './SettingsText';

type RequestProxyDraft = SettingsDraft['requestProxy'];

type SettingsSystemSectionProps = {
    requestProxyAllowed: boolean;
    proxy: RequestProxyDraft;
    tr: SettingsTranslate;
    onPatchProxy: (patch: Partial<RequestProxyDraft>) => void;
};

export function SettingsSystemSection({
    requestProxyAllowed,
    proxy,
    tr,
    onPatchProxy,
}: SettingsSystemSectionProps) {
    const [proxyOpen, setProxyOpen] = useState(() => proxy.enabled);
    const [proxyFocusTick, setProxyFocusTick] = useState(0);
    const requestProxyUrlRef = useRef<HTMLInputElement>(null);

    // One-shot focus intent: enabling the proxy expands the disclosure and
    // focuses the URL field in the same commit, without timeouts. The tick
    // counter makes repeated enable toggles re-fire the effect.
    useLayoutEffect(() => {
        if (proxyFocusTick === 0) {
            return;
        }
        requestProxyUrlRef.current?.focus();
    }, [proxyFocusTick]);

    if (!requestProxyAllowed && !proxy.enabled) return null;
    const proxyFieldsDisabled = !proxy.enabled || !requestProxyAllowed;

    function setRequestProxyEnabled(enabled: boolean): void {
        onPatchProxy({ enabled });
        if (!enabled) {
            return;
        }
        setProxyOpen(true);
        setProxyFocusTick(tick => tick + 1);
    }

    return (
        <SettingsSection title={tr('System')} icon="fa-sliders">
            <details
                className="tt-settings-disclosure"
                open={proxyOpen}
                onToggle={event => setProxyOpen(event.currentTarget.open)}
            >
                <summary>
                    <span>{tr('Request Proxy')}</span>
                    <span className="tt-settings-summary-meta">
                        <small>{requestProxySummary(proxy, tr)}</small>
                        <i className="fa-solid fa-chevron-down" aria-hidden="true"></i>
                    </span>
                </summary>
                <div className="tt-settings-disclosure-body">
                    <SettingRow label={tr('Enable Request Proxy')}>
                        <ToggleSwitch
                            checked={proxy.enabled}
                            ariaLabel={tr('Enable Request Proxy')}
                            onChange={setRequestProxyEnabled}
                        />
                    </SettingRow>
                    <SettingRow label={tr('Request Proxy URL')}>
                        <input
                            ref={requestProxyUrlRef}
                            className="text_pole tt-settings-input"
                            type="text"
                            value={proxy.url}
                            disabled={proxyFieldsDisabled}
                            placeholder="http://127.0.0.1:7890"
                            aria-label={tr('Request Proxy URL')}
                            onChange={event => onPatchProxy({ url: event.target.value })}
                        />
                    </SettingRow>
                    <div className="tt-settings-stack">
                        <span>{tr('Bypass (one per line)')}</span>
                        <textarea
                            rows={6}
                            value={proxy.bypass}
                            disabled={proxyFieldsDisabled}
                            placeholder={'localhost\n127.0.0.1\n10.0.0.0/8'}
                            aria-label={tr('Bypass (one per line)')}
                            onChange={event => onPatchProxy({ bypass: event.target.value })}
                        ></textarea>
                        <small className="tt-settings-section-note">
                            {tr('Matching hosts will connect directly (no proxy).')}
                        </small>
                    </div>
                    <small className="tt-settings-section-note">{tr('Applies to all backend requests.')}</small>
                </div>
            </details>
        </SettingsSection>
    );
}
