(() => {
  'use strict';

  // =========================================================================
  // BIZZY PAYMENT GATEWAYS HUB — M-Pesa STK Push, Paystack, Flutterwave,
  // Stripe & Pesapal Configuration, Customer Collection & PoS Inline STK
  // =========================================================================

  const PROVIDER_BRAND = {
    mpesa: {
      icon: '📱',
      color: '#16a34a',
      gradient: 'linear-gradient(135deg, #15803d 0%, #16a34a 55%, #22c55e 100%)',
      badges: ['STK Push', 'Paybill / Till', 'KES'],
      docsHint: 'Get Consumer Key, Secret & Passkey from developer.safaricom.co.ke (Daraja Sandbox Shortcode: 174379).',
    },
    paystack: {
      icon: '💳',
      color: '#0ba4db',
      gradient: 'linear-gradient(135deg, #0369a1 0%, #0ba4db 60%, #38bdf8 100%)',
      badges: ['Cards', 'M-Pesa', 'Bank & USSD'],
      docsHint: 'Find your Test/Live Secret & Public Keys under Settings → API Keys & Webhooks in dashboard.paystack.com.',
    },
    flutterwave: {
      icon: '🦋',
      color: '#d97706',
      gradient: 'linear-gradient(135deg, #b45309 0%, #f59e0b 60%, #fbbf24 100%)',
      badges: ['Pan-African', 'Cards & Mobile', '30+ Countries'],
      docsHint: 'Copy your API Keys & Secret Hash (verif-hash) from Settings → API Keys / Webhooks in dashboard.flutterwave.com.',
    },
    stripe: {
      icon: '⚡',
      color: '#635bff',
      gradient: 'linear-gradient(135deg, #4338ca 0%, #635bff 60%, #818cf8 100%)',
      badges: ['Global Cards', 'Apple / Google Pay', '135+ Currencies'],
      docsHint: 'Copy your Secret Key, Publishable Key & Webhook Signing Secret (whsec_...) from dashboard.stripe.com/apikeys.',
    },
    pesapal: {
      icon: '🌍',
      color: '#0284c7',
      gradient: 'linear-gradient(135deg, #1e40af 0%, #0284c7 60%, #06b6d4 100%)',
      badges: ['East Africa', 'M-Pesa & Airtel', 'Visa / Mastercard'],
      docsHint: 'Use Pesapal v3 Consumer Key & Secret from your Pesapal merchant portal (IPN registers automatically if blank).',
    },
  };

  const PAYSTACK_CHANNELS = [
    { id: 'card', label: 'Debit / Credit Cards' },
    { id: 'mobile_money', label: 'Mobile Money (M-Pesa / MTN)' },
    { id: 'bank', label: 'Bank Account' },
    { id: 'ussd', label: 'USSD' },
    { id: 'bank_transfer', label: 'Bank Transfer' },
    { id: 'qr', label: 'QR Code' },
  ];

  const uiState = {
    selectedProvider: 'mpesa',
    integrations: [],
    requests: [],
    summary: { total_succeeded_cents: 0, pending_count: 0, stk_count: 0, succeeded_count: 0 },
    reqProviderFilter: 'all',
    reqStatusFilter: 'all',
    testingProvider: null,
    savingProvider: null,
  };

  // =========================================================================
  // Shared Provider Cache & Helpers
  // =========================================================================

  async function ensureProvidersLoaded(ctx, force = false) {
    if (!force && Array.isArray(ctx.state.paymentProviders) && ctx.state.paymentProviders.length > 0) {
      return ctx.state.paymentProviders;
    }
    try {
      const list = await ctx.api('/payments/providers');
      ctx.state.paymentProviders = Array.isArray(list) ? list : [];
    } catch {
      ctx.state.paymentProviders = [];
    }
    return ctx.state.paymentProviders;
  }

  function isMpesaStkReady(providers) {
    if (!Array.isArray(providers)) return false;
    const mp = providers.find((p) => p.provider === 'mpesa');
    return Boolean(mp && mp.ready);
  }

  function getReadyProviders(providers) {
    if (!Array.isArray(providers)) return [];
    return providers.filter((p) => p.ready);
  }

  function requestStatusBadge(status) {
    const map = {
      succeeded: ['badge-emerald', 'Paid'],
      pending: ['badge-amber', 'Pending'],
      processing: ['badge-sky', 'Processing'],
      failed: ['badge-rose', 'Failed'],
      cancelled: ['badge-muted', 'Cancelled'],
      expired: ['badge-muted', 'Expired'],
    };
    const [cls, label] = map[status] || ['badge-muted', status || 'Unknown'];
    return `<span class="badge ${cls}">${label}</span>`;
  }

  function providerStatusPill(integ) {
    if (!integ.enabled) {
      return '<span class="badge badge-muted">Disabled</span>';
    }
    if (!integ.configured) {
      return '<span class="badge badge-amber">Needs API Keys</span>';
    }
    if (integ.simulate_locally && integ.environment === 'sandbox') {
      return '<span class="badge badge-sky">Active · Sandbox Sim</span>';
    }
    if (integ.environment === 'live') {
      return '<span class="badge badge-emerald">Active · Live</span>';
    }
    return '<span class="badge badge-primary">Active · Sandbox</span>';
  }

  function copyToClipboard(text, ctx, label = 'Copied to clipboard!') {
    if (!text) return;
    if (navigator.clipboard?.writeText) {
      navigator.clipboard.writeText(text).then(
        () => ctx.toast(label, 'success'),
        () => fallbackCopy(text, ctx, label),
      );
    } else {
      fallbackCopy(text, ctx, label);
    }
  }

  function fallbackCopy(text, ctx, label) {
    const ta = document.createElement('textarea');
    ta.value = text;
    ta.style.position = 'fixed';
    ta.style.opacity = '0';
    document.body.appendChild(ta);
    ta.select();
    try {
      document.execCommand('copy');
      ctx.toast(label, 'success');
    } catch {
      ctx.toast('Copy failed — please select and copy manually.', 'error');
    }
    ta.remove();
  }

  // =========================================================================
  // 1. Settings Tab: Payment Gateways & API Keys Hub
  // =========================================================================

  async function renderIntegrationsTab(body, s, isAdmin, ctx, root) {
    body.innerHTML = '<div class="card"><div class="card-body"><div class="empty-state"><p>Loading payment gateway configurations...</p></div></div></div>';

    try {
      const [integRes, reqRes] = await Promise.all([
        isAdmin ? ctx.api('/payments/integrations') : ctx.api('/payments/providers'),
        ctx.api(`/payments/requests?provider=${encodeURIComponent(uiState.reqProviderFilter)}&status=${encodeURIComponent(uiState.reqStatusFilter)}&limit=30`),
      ]);
      uiState.integrations = Array.isArray(integRes) ? integRes : [];
      uiState.requests = Array.isArray(reqRes?.items) ? reqRes.items : [];
      uiState.summary = reqRes?.summary || uiState.summary;
      if (isAdmin) {
        ctx.state.paymentProviders = uiState.integrations.map((x) => ({
          provider: x.provider,
          name: x.name,
          short_name: x.short_name,
          tagline: x.tagline,
          region: x.region,
          enabled: x.enabled,
          configured: x.configured,
          ready: x.ready,
          environment: x.environment,
          simulate_locally: x.simulate_locally,
          flows: x.flows,
          supports_stk_push: x.flows.includes('stk_push'),
          supports_checkout_link: x.flows.includes('checkout_link'),
          settlement_account: x.public_config?.settlement_account || 'Bank',
        }));
      }
    } catch (err) {
      body.innerHTML = `<div class="card"><div class="card-body"><div class="empty-state"><h3>Could not load Payment Gateways</h3><p>${ctx.esc(err.message)}</p></div></div></div>`;
      return;
    }

    const activeCount = uiState.integrations.filter((i) => i.ready).length;
    const selected = uiState.integrations.find((i) => i.provider === uiState.selectedProvider) || uiState.integrations[0];
    if (!selected) return;

    const brand = PROVIDER_BRAND[selected.provider] || PROVIDER_BRAND.mpesa;
    const origin = window.location.origin;
    const fullWebhookUrl = `${origin}${selected.webhook_path || `/api/payments/webhooks/${selected.provider}`}`;

    body.innerHTML = `
      <div style="display:flex;flex-direction:column;gap:18px;">
        <!-- KPI Summary Strip -->
        <div class="grid-4" style="grid-template-columns:repeat(4,minmax(0,1fr));gap:12px;">
          <div class="kpi-card">
            <span class="kpi-label">Active Gateways</span>
            <div class="kpi-value num">${activeCount} <span style="font-size:13px;font-weight:600;color:var(--text-muted);">/ ${uiState.integrations.length}</span></div>
          </div>
          <div class="kpi-card">
            <span class="kpi-label">Collected Online</span>
            <div class="kpi-value num" style="color:var(--emerald);">${ctx.esc(ctx.formatMoney(uiState.summary.total_succeeded_cents || 0))}</div>
          </div>
          <div class="kpi-card">
            <span class="kpi-label">M-Pesa STK Pushes</span>
            <div class="kpi-value num">${uiState.summary.stk_count || 0}</div>
          </div>
          <div class="kpi-card">
            <span class="kpi-label">Awaiting Customer</span>
            <div class="kpi-value num" style="color:var(--amber);">${uiState.summary.pending_count || 0}</div>
          </div>
        </div>

        <!-- Platform Selector Grid -->
        <div class="pg-provider-grid">
          ${uiState.integrations.map((integ) => {
            const b = PROVIDER_BRAND[integ.provider] || PROVIDER_BRAND.mpesa;
            const isSel = integ.provider === selected.provider;
            return `
              <button type="button" class="pg-provider-card ${isSel ? 'active' : ''}" data-pg-select="${ctx.esc(integ.provider)}">
                <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;width:100%;">
                  <span class="pg-provider-icon" style="background:${b.gradient};">${b.icon}</span>
                  ${providerStatusPill(integ)}
                </div>
                <div style="text-align:left;width:100%;">
                  <div style="font-weight:800;font-size:13.5px;color:var(--text);">${ctx.esc(integ.short_name)}</div>
                  <div style="font-size:11.5px;color:var(--text-muted);margin-top:2px;line-height:1.35;">${ctx.esc(integ.region)}</div>
                </div>
                <div class="pg-chip-row">
                  ${b.badges.map((tag) => `<span class="pg-chip">${ctx.esc(tag)}</span>`).join('')}
                </div>
              </button>
            `;
          }).join('')}
        </div>

        <!-- Selected Provider Configuration Card -->
        ${isAdmin ? renderAdminConfigCard(selected, brand, fullWebhookUrl, ctx) : renderMemberReadOnlyCard(selected, brand, ctx)}

        <!-- Live Payment Requests & STK Push History -->
        <div class="card">
          <div class="card-header" style="flex-wrap:wrap;gap:10px;">
            <div>
              <h3 class="card-title">Customer Payment Requests &amp; STK Push Log</h3>
              <p class="card-subtitle">Real-time record of M-Pesa STK prompts and gateway checkout links</p>
            </div>
            <div style="display:flex;gap:8px;align-items:center;flex-wrap:wrap;">
              <select class="select" id="pg-req-prov-filter" style="width:auto;padding:6px 10px;font-size:12.5px;">
                <option value="all" ${uiState.reqProviderFilter === 'all' ? 'selected' : ''}>All Platforms</option>
                <option value="mpesa" ${uiState.reqProviderFilter === 'mpesa' ? 'selected' : ''}>M-Pesa</option>
                <option value="paystack" ${uiState.reqProviderFilter === 'paystack' ? 'selected' : ''}>Paystack</option>
                <option value="flutterwave" ${uiState.reqProviderFilter === 'flutterwave' ? 'selected' : ''}>Flutterwave</option>
                <option value="stripe" ${uiState.reqProviderFilter === 'stripe' ? 'selected' : ''}>Stripe</option>
                <option value="pesapal" ${uiState.reqProviderFilter === 'pesapal' ? 'selected' : ''}>Pesapal</option>
              </select>
              <select class="select" id="pg-req-status-filter" style="width:auto;padding:6px 10px;font-size:12.5px;">
                <option value="all" ${uiState.reqStatusFilter === 'all' ? 'selected' : ''}>All Statuses</option>
                <option value="pending" ${uiState.reqStatusFilter === 'pending' ? 'selected' : ''}>Pending</option>
                <option value="succeeded" ${uiState.reqStatusFilter === 'succeeded' ? 'selected' : ''}>Paid</option>
                <option value="failed" ${uiState.reqStatusFilter === 'failed' ? 'selected' : ''}>Failed</option>
                <option value="cancelled" ${uiState.reqStatusFilter === 'cancelled' ? 'selected' : ''}>Cancelled</option>
              </select>
              <button type="button" class="btn btn-primary btn-sm" id="pg-launch-collect-btn">📲 Send STK Push / Collect</button>
            </div>
          </div>
          <div class="table-wrap">
            <table>
              <thead>
                <tr>
                  <th>Reference &amp; Time</th>
                  <th>Platform</th>
                  <th>Customer</th>
                  <th class="text-right">Amount</th>
                  <th>Status &amp; Receipt</th>
                  <th class="text-right">Actions</th>
                </tr>
              </thead>
              <tbody>
                ${uiState.requests.length === 0
                  ? '<tr><td colspan="6"><div class="empty-state"><p>No payment requests sent yet. Enable a gateway above and click <strong>Send STK Push / Collect</strong> to charge a customer.</p></div></td></tr>'
                  : uiState.requests.map((r) => `
                    <tr>
                      <td>
                        <div class="num" style="font-weight:700;font-size:12.5px;">${ctx.esc(r.reference)}</div>
                        <div style="font-size:11.5px;color:var(--text-muted);">${ctx.esc((r.created_at || '').slice(0, 16).replace('T', ' '))} ${r.simulated ? '<span class="badge badge-sky" style="font-size:10px;padding:1px 5px;">Sim</span>' : ''}</div>
                      </td>
                      <td>
                        <div style="font-weight:700;font-size:12.5px;text-transform:capitalize;">${ctx.esc(r.provider === 'mpesa' ? 'M-Pesa' : r.provider)}</div>
                        <div style="font-size:11px;color:var(--text-muted);">${r.flow === 'stk_push' ? '📲 STK Push' : '🔗 Checkout Link'} · ${ctx.esc(r.target_account)}</div>
                      </td>
                      <td>
                        <div style="font-weight:600;font-size:12.5px;">${ctx.esc(r.customer_name || 'Customer')}</div>
                        <div class="num" style="font-size:11.5px;color:var(--text-muted);">${ctx.esc(r.customer_phone || r.customer_email || r.description)}</div>
                      </td>
                      <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(r.amount_cents))}</td>
                      <td>
                        <div>${requestStatusBadge(r.status)}</div>
                        ${r.provider_receipt ? `<div class="num" style="font-size:11.5px;color:var(--emerald);font-weight:700;margin-top:3px;">Ref: ${ctx.esc(r.provider_receipt)}</div>` : ''}
                        ${r.failure_reason ? `<div style="font-size:11px;color:var(--rose);margin-top:2px;">${ctx.esc(r.failure_reason)}</div>` : ''}
                      </td>
                      <td class="text-right">
                        <div style="display:inline-flex;gap:5px;flex-wrap:wrap;justify-content:flex-end;">
                          ${r.checkout_url ? `<button type="button" class="btn btn-secondary btn-sm" data-pg-copy-url="${ctx.esc(r.checkout_url)}">Copy Link</button>` : ''}
                          ${(r.status === 'pending' || r.status === 'processing') && !r.simulated
                            ? `<button type="button" class="btn btn-secondary btn-sm" data-pg-verify="${ctx.esc(r.id)}">↻ Check</button>`
                            : ''}
                          ${(r.status === 'pending' || r.status === 'processing') && r.simulated
                            ? `<button type="button" class="btn btn-success btn-sm" data-pg-sim-ok="${ctx.esc(r.id)}">✓ Sim Paid</button>
                               <button type="button" class="btn btn-ghost btn-sm" data-pg-sim-fail="${ctx.esc(r.id)}">✕ Cancel</button>`
                            : ''}
                        </div>
                      </td>
                    </tr>
                  `).join('')}
              </tbody>
            </table>
          </div>
        </div>
      </div>
    `;

    // Wire provider card switches
    body.querySelectorAll('[data-pg-select]').forEach((btn) => {
      btn.onclick = () => {
        uiState.selectedProvider = btn.dataset.pgSelect;
        renderIntegrationsTab(body, s, isAdmin, ctx, root);
      };
    });

    // Wire filters & collect trigger
    document.getElementById('pg-req-prov-filter').onchange = (e) => {
      uiState.reqProviderFilter = e.target.value;
      renderIntegrationsTab(body, s, isAdmin, ctx, root);
    };
    document.getElementById('pg-req-status-filter').onchange = (e) => {
      uiState.reqStatusFilter = e.target.value;
      renderIntegrationsTab(body, s, isAdmin, ctx, root);
    };
    document.getElementById('pg-launch-collect-btn').onclick = () => {
      openCollectModal(ctx, {
        defaultProvider: selected.ready ? selected.provider : undefined,
        onComplete: () => renderIntegrationsTab(body, s, isAdmin, ctx, root),
      });
    };

    // Wire log actions
    body.querySelectorAll('[data-pg-copy-url]').forEach((b) => {
      b.onclick = () => copyToClipboard(b.dataset.pgCopyUrl, ctx, 'Checkout link copied!');
    });
    body.querySelectorAll('[data-pg-verify]').forEach((b) => {
      b.onclick = async () => {
        b.disabled = true;
        b.textContent = '...';
        try {
          const res = await ctx.api(`/payments/requests/${b.dataset.pgVerify}/verify`, { method: 'POST' });
          ctx.toast(res.message || 'Status refreshed.', res.request?.status === 'succeeded' ? 'success' : 'info');
          renderIntegrationsTab(body, s, isAdmin, ctx, root);
        } catch (err) {
          ctx.toast(err.message, 'error');
          b.disabled = false;
          b.textContent = '↻ Check';
        }
      };
    });
    body.querySelectorAll('[data-pg-sim-ok]').forEach((b) => {
      b.onclick = async () => {
        try {
          const res = await ctx.api(`/payments/requests/${b.dataset.pgSimOk}/simulate`, {
            method: 'POST',
            body: JSON.stringify({ outcome: 'succeeded' }),
          });
          ctx.toast(res.message, 'success');
          renderIntegrationsTab(body, s, isAdmin, ctx, root);
        } catch (err) { ctx.toast(err.message, 'error'); }
      };
    });
    body.querySelectorAll('[data-pg-sim-fail]').forEach((b) => {
      b.onclick = async () => {
        try {
          const res = await ctx.api(`/payments/requests/${b.dataset.pgSimFail}/simulate`, {
            method: 'POST',
            body: JSON.stringify({ outcome: 'cancelled' }),
          });
          ctx.toast(res.message);
          renderIntegrationsTab(body, s, isAdmin, ctx, root);
        } catch (err) { ctx.toast(err.message, 'error'); }
      };
    });

    if (isAdmin) {
      wireAdminConfigHandlers(body, selected, fullWebhookUrl, s, ctx, root);
    }
  }

  function secretFieldHtml(name, label, placeholder, integ, ctx, requiredHint = false) {
    const isSet = Boolean(integ.secret_flags?.[name]);
    const masked = integ.masked_secrets?.[name] || '';
    return `
      <div class="form-field">
        <label style="display:flex;justify-content:space-between;align-items:center;gap:6px;">
          <span>${ctx.esc(label)}${requiredHint ? ' *' : ''}</span>
          ${isSet ? `<span class="badge badge-emerald" style="font-size:10px;padding:1px 6px;">Saved ${ctx.esc(masked)}</span>` : '<span style="font-size:11px;color:var(--text-soft);">Not set</span>'}
        </label>
        <div style="display:flex;gap:6px;">
          <input class="input num" type="password" autocomplete="new-password" data-secret-input="${ctx.esc(name)}" placeholder="${isSet ? 'Leave blank to keep saved secret' : ctx.esc(placeholder)}" />
          <button type="button" class="btn btn-ghost btn-sm" data-toggle-vis="${ctx.esc(name)}" title="Show / Hide">👁</button>
          ${isSet ? `<button type="button" class="btn btn-ghost btn-sm" data-clear-secret="${ctx.esc(name)}" title="Remove saved key" style="color:var(--rose);">✕</button>` : ''}
        </div>
        <input type="hidden" data-clear-flag="${ctx.esc(name)}" value="0" />
      </div>
    `;
  }

  function renderProviderSpecificFields(integ, fullWebhookUrl, ctx) {
    const pc = integ.public_config || {};
    switch (integ.provider) {
      case 'mpesa':
        return `
          <div class="form-grid" style="grid-template-columns:repeat(2,minmax(0,1fr));">
            ${secretFieldHtml('consumer_key', 'Daraja Consumer Key (API Key)', 'e.g. aBcD1234ConsumerKey...', integ, ctx, true)}
            ${secretFieldHtml('consumer_secret', 'Daraja Consumer Secret', 'e.g. xYz9876ConsumerSecret...', integ, ctx, true)}
            ${secretFieldHtml('passkey', 'Lipa Na M-Pesa Online Passkey', 'bfb279f9aa9bdbcf158e97dd71a467cd...', integ, ctx, true)}
            <div class="form-field">
              <label>Business Shortcode (Paybill / Store No.) *</label>
              <input class="input num" name="shortcode" value="${ctx.esc(pc.shortcode || '')}" placeholder="e.g. 174379 (sandbox) or your Paybill" />
            </div>
            <div class="form-field">
              <label>Transaction Type</label>
              <select class="select" name="transaction_type">
                <option value="CustomerPayBillOnline" ${(pc.transaction_type || 'CustomerPayBillOnline') === 'CustomerPayBillOnline' ? 'selected' : ''}>Paybill (CustomerPayBillOnline)</option>
                <option value="CustomerBuyGoodsOnline" ${pc.transaction_type === 'CustomerBuyGoodsOnline' ? 'selected' : ''}>Buy Goods Till (CustomerBuyGoodsOnline)</option>
              </select>
            </div>
            <div class="form-field">
              <label>Till / PartyB Number (optional, for Buy Goods)</label>
              <input class="input num" name="party_b" value="${ctx.esc(pc.party_b || '')}" placeholder="Leave blank if same as Shortcode" />
            </div>
            <div class="form-field">
              <label>Default Account Reference Prefix</label>
              <input class="input" name="account_reference_prefix" maxlength="12" value="${ctx.esc(pc.account_reference_prefix || 'BIZZY')}" placeholder="e.g. BIZZY" />
            </div>
            <div class="form-field">
              <label>Credit Into Ledger Account</label>
              <select class="select" name="settlement_account">
                <option value="Mpesa" ${(pc.settlement_account || 'Mpesa') === 'Mpesa' ? 'selected' : ''}>M-Pesa Account</option>
                <option value="Bank" ${pc.settlement_account === 'Bank' ? 'selected' : ''}>Bank Account</option>
              </select>
            </div>
            <div class="form-field full" style="grid-column:1/-1;">
              <label>Public HTTPS Callback URL (Safaricom posts STK results here)</label>
              <div style="display:flex;gap:6px;">
                <input class="input num" name="callback_url" id="pg-callback-input" value="${ctx.esc(pc.callback_url || '')}" placeholder="${ctx.esc(fullWebhookUrl)}" />
                <button type="button" class="btn btn-secondary btn-sm" id="pg-fill-callback-btn">Use This Server URL</button>
              </div>
              <div class="rs-hint">Safaricom requires a publicly reachable HTTPS URL for live/sandbox callbacks. For local offline testing, enable <strong>Local Sandbox Simulator</strong> below.</div>
            </div>
            ${secretFieldHtml('webhook_secret', 'Optional Callback Token (appended as ?token=...)', 'Random secret to authenticate callbacks', integ, ctx)}
          </div>
        `;

      case 'paystack': {
        const channels = Array.isArray(pc.channels) ? pc.channels : ['card', 'mobile_money', 'bank', 'ussd', 'bank_transfer'];
        return `
          <div class="form-grid" style="grid-template-columns:repeat(2,minmax(0,1fr));">
            ${secretFieldHtml('secret_key', 'Paystack Secret Key', 'sk_test_... or sk_live_...', integ, ctx, true)}
            <div class="form-field">
              <label>Paystack Public Key</label>
              <input class="input num" name="public_key" value="${ctx.esc(pc.public_key || '')}" placeholder="pk_test_... or pk_live_..." />
            </div>
            <div class="form-field">
              <label>Callback Redirect URL (optional)</label>
              <input class="input" name="callback_url" value="${ctx.esc(pc.callback_url || '')}" placeholder="https://your-domain.com/#invoices" />
            </div>
            <div class="form-field">
              <label>Currency Override (optional)</label>
              <input class="input" name="currency_override" value="${ctx.esc(pc.currency_override || '')}" placeholder="Leave blank to use workspace currency (e.g. KES, NGN, GHS, ZAR)" />
            </div>
            <div class="form-field">
              <label>Credit Into Ledger Account</label>
              <select class="select" name="settlement_account">
                <option value="Bank" ${(pc.settlement_account || 'Bank') === 'Bank' ? 'selected' : ''}>Bank Account</option>
                <option value="Mpesa" ${pc.settlement_account === 'Mpesa' ? 'selected' : ''}>M-Pesa Account</option>
              </select>
            </div>
            ${secretFieldHtml('webhook_secret', 'Webhook Secret (optional, defaults to Secret Key)', 'Uses Paystack Secret Key for HMAC-SHA512 by default', integ, ctx)}
            <div class="form-field full" style="grid-column:1/-1;">
              <label>Enabled Checkout Payment Channels</label>
              <div style="display:flex;gap:10px;flex-wrap:wrap;padding:8px 10px;border:1px solid var(--border);border-radius:var(--radius-sm);background:var(--surface-subtle);">
                ${PAYSTACK_CHANNELS.map((ch) => `
                  <label style="display:inline-flex;align-items:center;gap:6px;font-size:12.5px;cursor:pointer;">
                    <input type="checkbox" name="ps_channel" value="${ch.id}" ${channels.includes(ch.id) ? 'checked' : ''} />
                    ${ctx.esc(ch.label)}
                  </label>
                `).join('')}
              </div>
            </div>
          </div>
        `;
      }

      case 'flutterwave':
        return `
          <div class="form-grid" style="grid-template-columns:repeat(2,minmax(0,1fr));">
            ${secretFieldHtml('secret_key', 'Flutterwave Secret Key', 'FLWSECK_TEST-... or FLWSECK-...', integ, ctx, true)}
            <div class="form-field">
              <label>Flutterwave Public Key</label>
              <input class="input num" name="public_key" value="${ctx.esc(pc.public_key || '')}" placeholder="FLWPUBK_TEST-... or FLWPUBK-..." />
            </div>
            ${secretFieldHtml('encryption_key', 'Encryption Key (optional)', 'FLWSECK_TEST...', integ, ctx)}
            ${secretFieldHtml('webhook_secret', 'Webhook Secret Hash (verif-hash)', 'Matches Secret Hash in Flutterwave Webhooks', integ, ctx)}
            <div class="form-field">
              <label>Payment Options</label>
              <input class="input" name="payment_options" value="${ctx.esc(pc.payment_options || 'card,mpesa,mobilemoneykenya,ussd,banktransfer')}" />
            </div>
            <div class="form-field">
              <label>Redirect URL</label>
              <input class="input" name="redirect_url" value="${ctx.esc(pc.redirect_url || '')}" placeholder="https://your-domain.com/#invoices" />
            </div>
            <div class="form-field">
              <label>Currency Override (optional)</label>
              <input class="input" name="currency_override" value="${ctx.esc(pc.currency_override || '')}" placeholder="e.g. KES, NGN, UGX, TZS, USD" />
            </div>
            <div class="form-field">
              <label>Credit Into Ledger Account</label>
              <select class="select" name="settlement_account">
                <option value="Bank" ${(pc.settlement_account || 'Bank') === 'Bank' ? 'selected' : ''}>Bank Account</option>
                <option value="Mpesa" ${pc.settlement_account === 'Mpesa' ? 'selected' : ''}>M-Pesa Account</option>
              </select>
            </div>
          </div>
        `;

      case 'stripe':
        return `
          <div class="form-grid" style="grid-template-columns:repeat(2,minmax(0,1fr));">
            ${secretFieldHtml('secret_key', 'Stripe Secret Key', 'sk_test_... or sk_live_...', integ, ctx, true)}
            <div class="form-field">
              <label>Stripe Publishable Key</label>
              <input class="input num" name="publishable_key" value="${ctx.esc(pc.publishable_key || '')}" placeholder="pk_test_... or pk_live_..." />
            </div>
            ${secretFieldHtml('webhook_secret', 'Webhook Signing Secret (whsec_...)', 'whsec_...', integ, ctx)}
            <div class="form-field">
              <label>Currency Override (optional)</label>
              <input class="input" name="currency_override" value="${ctx.esc(pc.currency_override || '')}" placeholder="e.g. USD, EUR, GBP, KES" />
            </div>
            <div class="form-field">
              <label>Checkout Success URL</label>
              <input class="input" name="success_url" value="${ctx.esc(pc.success_url || '')}" placeholder="https://your-domain.com/#invoices?paid=1" />
            </div>
            <div class="form-field">
              <label>Checkout Cancel URL</label>
              <input class="input" name="cancel_url" value="${ctx.esc(pc.cancel_url || '')}" placeholder="https://your-domain.com/#invoices" />
            </div>
            <div class="form-field">
              <label>Credit Into Ledger Account</label>
              <select class="select" name="settlement_account">
                <option value="Bank" ${(pc.settlement_account || 'Bank') === 'Bank' ? 'selected' : ''}>Bank Account</option>
                <option value="Mpesa" ${pc.settlement_account === 'Mpesa' ? 'selected' : ''}>M-Pesa Account</option>
              </select>
            </div>
          </div>
        `;

      case 'pesapal':
        return `
          <div class="form-grid" style="grid-template-columns:repeat(2,minmax(0,1fr));">
            ${secretFieldHtml('consumer_key', 'Pesapal Consumer Key', 'Your Pesapal v3 Consumer Key', integ, ctx, true)}
            ${secretFieldHtml('consumer_secret', 'Pesapal Consumer Secret', 'Your Pesapal v3 Consumer Secret', integ, ctx, true)}
            <div class="form-field">
              <label>IPN Notification ID (optional)</label>
              <input class="input num" name="ipn_id" value="${ctx.esc(pc.ipn_id || '')}" placeholder="Auto-registered if left blank" />
            </div>
            <div class="form-field">
              <label>Callback Redirect URL</label>
              <input class="input" name="callback_url" value="${ctx.esc(pc.callback_url || '')}" placeholder="https://your-domain.com/#invoices" />
            </div>
            <div class="form-field">
              <label>Custom IPN Endpoint URL (optional)</label>
              <input class="input" name="ipn_url" value="${ctx.esc(pc.ipn_url || '')}" placeholder="${ctx.esc(fullWebhookUrl)}" />
            </div>
            <div class="form-field">
              <label>Currency Override (optional)</label>
              <input class="input" name="currency_override" value="${ctx.esc(pc.currency_override || '')}" placeholder="e.g. KES, UGX, TZS, USD" />
            </div>
            <div class="form-field">
              <label>Credit Into Ledger Account</label>
              <select class="select" name="settlement_account">
                <option value="Bank" ${(pc.settlement_account || 'Bank') === 'Bank' ? 'selected' : ''}>Bank Account</option>
                <option value="Mpesa" ${pc.settlement_account === 'Mpesa' ? 'selected' : ''}>M-Pesa Account</option>
              </select>
            </div>
            ${secretFieldHtml('webhook_secret', 'Optional IPN Security Token', 'Random token appended as ?token=...', integ, ctx)}
          </div>
        `;

      default:
        return '';
    }
  }

  function renderAdminConfigCard(integ, brand, fullWebhookUrl, ctx) {
    return `
      <form class="card" id="pg-config-form">
        <div class="card-header" style="flex-wrap:wrap;gap:12px;">
          <div style="display:flex;align-items:center;gap:12px;">
            <span class="pg-provider-icon" style="background:${brand.gradient};width:42px;height:42px;font-size:20px;">${brand.icon}</span>
            <div>
              <h3 class="card-title" style="display:flex;align-items:center;gap:8px;">
                ${ctx.esc(integ.name)} ${providerStatusPill(integ)}
              </h3>
              <p class="card-subtitle">${ctx.esc(integ.tagline)}</p>
            </div>
          </div>
          <label class="rs-toggle-row" style="margin:0;padding:8px 12px;">
            <input type="checkbox" name="enabled" ${integ.enabled ? 'checked' : ''} />
            <div><strong>Enable ${ctx.esc(integ.short_name)}</strong></div>
          </label>
        </div>

        <div class="card-body" style="display:flex;flex-direction:column;gap:16px;">
          <div class="pg-info-banner">
            <div>
              <strong>Setup Hint:</strong> ${ctx.esc(brand.docsHint)}
            </div>
            <div style="display:flex;align-items:center;gap:8px;margin-top:6px;flex-wrap:wrap;">
              <span style="font-size:11.5px;color:var(--text-muted);font-weight:700;">Webhook Endpoint:</span>
              <code class="pg-webhook-code">${ctx.esc(fullWebhookUrl)}</code>
              <button type="button" class="btn btn-secondary btn-sm" id="pg-copy-webhook-btn" style="padding:3px 9px;font-size:11.5px;">Copy Webhook URL</button>
            </div>
          </div>

          <div class="form-grid" style="grid-template-columns:repeat(2,minmax(0,1fr));">
            <div class="form-field">
              <label>Environment Mode</label>
              <select class="select" name="environment" id="pg-env-select">
                <option value="sandbox" ${integ.environment !== 'live' ? 'selected' : ''}>Sandbox / Test Mode</option>
                <option value="live" ${integ.environment === 'live' ? 'selected' : ''}>Live Production</option>
              </select>
            </div>
            <div class="form-field" style="justify-content:flex-end;">
              <label class="rs-toggle-row" style="margin:0;padding:8px 12px;" id="pg-sim-wrap">
                <input type="checkbox" name="simulate_locally" id="pg-sim-check" ${integ.simulate_locally && integ.environment !== 'live' ? 'checked' : ''} ${integ.environment === 'live' ? 'disabled' : ''} />
                <div>
                  <strong>Local Sandbox Simulator</strong>
                  <span>Test STK Push &amp; checkout offline without external keys/ngrok</span>
                </div>
              </label>
            </div>
          </div>

          ${renderProviderSpecificFields(integ, fullWebhookUrl, ctx)}

          ${integ.last_tested_at ? `
            <div class="pg-test-result ${integ.last_test_status === 'ok' ? 'ok' : 'error'}">
              <strong>${integ.last_test_status === 'ok' ? '✓ Connection Verified' : '⚠ Connection Test Failed'}</strong>
              <span>${ctx.esc(integ.last_test_message)}</span>
              <span style="margin-left:auto;font-size:11px;opacity:0.75;">${ctx.esc(integ.last_tested_at.slice(0, 19).replace('T', ' '))} UTC</span>
            </div>
          ` : ''}

          <div style="display:flex;justify-content:space-between;align-items:center;gap:10px;flex-wrap:wrap;padding-top:10px;border-top:1px solid var(--border);">
            <div style="font-size:12px;color:var(--text-muted);">
              🔒 API secrets are stored exclusively in the admin gateway vault, masked after save, and excluded from workspace backups.
            </div>
            <div style="display:flex;gap:8px;flex-wrap:wrap;">
              <button type="button" class="btn btn-secondary" id="pg-test-btn" ${uiState.testingProvider === integ.provider ? 'disabled' : ''}>
                ${uiState.testingProvider === integ.provider ? 'Testing...' : '🔌 Test Connection'}
              </button>
              <button type="submit" class="btn btn-primary" id="pg-save-btn" ${uiState.savingProvider === integ.provider ? 'disabled' : ''}>
                ${uiState.savingProvider === integ.provider ? 'Saving...' : `Save ${ctx.esc(integ.short_name)} Settings`}
              </button>
            </div>
          </div>
        </div>
      </form>
    `;
  }

  function renderMemberReadOnlyCard(integ, brand, ctx) {
    return `
      <div class="card">
        <div class="card-header">
          <div style="display:flex;align-items:center;gap:12px;">
            <span class="pg-provider-icon" style="background:${brand.gradient};width:40px;height:40px;font-size:18px;">${brand.icon}</span>
            <div>
              <h3 class="card-title">${ctx.esc(integ.name)} ${providerStatusPill(integ)}</h3>
              <p class="card-subtitle">${ctx.esc(integ.tagline)}</p>
            </div>
          </div>
        </div>
        <div class="card-body">
          <p style="margin:0;font-size:13px;color:var(--text-muted);">
            API keys and gateway credentials can only be viewed or modified by a workspace <strong>Admin</strong>.
            ${integ.ready ? 'This gateway is enabled and ready for collecting customer payments in Invoices and PoS.' : 'Ask an Admin to configure and enable this gateway.'}
          </p>
        </div>
      </div>
    `;
  }

  function wireAdminConfigHandlers(body, integ, fullWebhookUrl, s, ctx, root) {
    const form = document.getElementById('pg-config-form');
    if (!form) return;

    document.getElementById('pg-copy-webhook-btn')?.addEventListener('click', () => {
      copyToClipboard(fullWebhookUrl, ctx, 'Webhook URL copied!');
    });
    document.getElementById('pg-fill-callback-btn')?.addEventListener('click', () => {
      const inp = document.getElementById('pg-callback-input');
      if (inp) inp.value = fullWebhookUrl;
    });

    const envSel = document.getElementById('pg-env-select');
    const simCheck = document.getElementById('pg-sim-check');
    if (envSel && simCheck) {
      envSel.onchange = () => {
        const isLive = envSel.value === 'live';
        if (isLive) simCheck.checked = false;
        simCheck.disabled = isLive;
      };
    }

    form.querySelectorAll('[data-toggle-vis]').forEach((btn) => {
      btn.onclick = () => {
        const inp = form.querySelector(`[data-secret-input="${btn.dataset.toggleVis}"]`);
        if (inp) inp.type = inp.type === 'password' ? 'text' : 'password';
      };
    });

    form.querySelectorAll('[data-clear-secret]').forEach((btn) => {
      btn.onclick = () => {
        const key = btn.dataset.clearSecret;
        const flag = form.querySelector(`[data-clear-flag="${key}"]`);
        const inp = form.querySelector(`[data-secret-input="${key}"]`);
        if (flag) flag.value = '1';
        if (inp) {
          inp.value = '';
          inp.placeholder = 'Will be cleared when you click Save';
        }
        btn.style.opacity = '0.4';
        ctx.toast(`Marked ${key} for removal — click Save to apply.`);
      };
    });

    const saveCurrentForm = async () => {
      const fd = new FormData(form);
      const environment = String(fd.get('environment') || 'sandbox');
      const enabled = form.querySelector('[name="enabled"]').checked;
      const simulate_locally = environment === 'sandbox' && Boolean(form.querySelector('[name="simulate_locally"]')?.checked);

      const public_config = {};
      for (const [k, v] of fd.entries()) {
        if (['enabled', 'environment', 'simulate_locally', 'ps_channel'].includes(k)) continue;
        public_config[k] = String(v).trim();
      }
      if (integ.provider === 'paystack') {
        const channels = fd.getAll('ps_channel').map(String);
        public_config.channels = channels.length > 0 ? channels : ['card', 'mobile_money'];
      }

      const secrets = {};
      const clear_secrets = [];
      form.querySelectorAll('[data-secret-input]').forEach((inp) => {
        const key = inp.dataset.secretInput;
        const val = inp.value.trim();
        const clearFlag = form.querySelector(`[data-clear-flag="${key}"]`)?.value === '1';
        if (val) secrets[key] = val;
        else if (clearFlag) clear_secrets.push(key);
      });

      return ctx.api(`/payments/integrations/${integ.provider}`, {
        method: 'PUT',
        body: JSON.stringify({
          enabled,
          environment,
          simulate_locally,
          public_config,
          secrets,
          clear_secrets,
        }),
      });
    };

    form.onsubmit = async (e) => {
      e.preventDefault();
      uiState.savingProvider = integ.provider;
      const btn = document.getElementById('pg-save-btn');
      if (btn) { btn.disabled = true; btn.textContent = 'Saving...'; }
      try {
        await saveCurrentForm();
        await ensureProvidersLoaded(ctx, true);
        ctx.toast(`${integ.short_name} integration settings saved!`, 'success');
      } catch (err) {
        ctx.toast(err.message, 'error');
      } finally {
        uiState.savingProvider = null;
        renderIntegrationsTab(body, s, true, ctx, root);
      }
    };

    document.getElementById('pg-test-btn')?.addEventListener('click', async () => {
      uiState.testingProvider = integ.provider;
      const btn = document.getElementById('pg-test-btn');
      if (btn) { btn.disabled = true; btn.textContent = 'Testing...'; }
      try {
        // Persist current form edits before testing so newly typed API keys are tested immediately
        await saveCurrentForm();
        const res = await ctx.api(`/payments/integrations/${integ.provider}/test`, { method: 'POST' });
        await ensureProvidersLoaded(ctx, true);
        ctx.toast(res.message, res.ok ? 'success' : 'error');
      } catch (err) {
        ctx.toast(err.message, 'error');
      } finally {
        uiState.testingProvider = null;
        renderIntegrationsTab(body, s, true, ctx, root);
      }
    });
  }

  // =========================================================================
  // 2. Collect Customer Payment Modal (M-Pesa STK Push & All Gateways)
  // =========================================================================

  async function openCollectModal(ctx, opts = {}) {
    const providers = await ensureProvidersLoaded(ctx, true);
    const ready = getReadyProviders(providers);

    if (ready.length === 0) {
      ctx.openModal({
        title: 'Collect Customer Payment',
        bodyHtml: `
          <div class="empty-state" style="padding:24px 12px;">
            <div style="font-size:36px;margin-bottom:8px;">🔌</div>
            <h3 style="margin:0 0 6px;">No Payment Gateways Enabled Yet</h3>
            <p style="max-width:420px;margin:0 auto 16px;">
              Add your M-Pesa Daraja, Paystack, Flutterwave, Stripe, or Pesapal API keys (or turn on Local Sandbox Simulator) to send STK Push prompts and payment links to customers.
            </p>
            <button type="button" class="btn btn-primary" id="pg-goto-settings-btn">⚙ Open Payment Gateways Settings</button>
          </div>
        `,
        onMount: () => {
          document.getElementById('pg-goto-settings-btn')?.addEventListener('click', () => {
            ctx.closeModal();
            openGatewaySettingsTab(ctx);
          });
        },
      });
      return;
    }

    const inv = opts.invoice || null;
    const contact = opts.contact || (inv?.contact_id ? (ctx.state.contacts || []).find((c) => c.id === inv.contact_id) : null);
    let contacts = ctx.state.contacts || [];
    if (!inv && contacts.length === 0) {
      try { contacts = await ctx.api('/contacts'); } catch { contacts = []; }
    }

    let selectedProvId = opts.defaultProvider && ready.some((p) => p.provider === opts.defaultProvider)
      ? opts.defaultProvider
      : ready[0].provider;

    const initialAmountCents = opts.amount_cents ?? inv?.total_cents ?? 0;
    const initialName = opts.customer_name || inv?.contact_name || contact?.name || '';
    const initialPhone = opts.customer_phone || contact?.phone || '';
    const initialEmail = opts.customer_email || contact?.email || '';
    const initialRef = opts.account_reference || inv?.invoice_number || '';
    const initialDesc = opts.description || (inv ? `Payment for ${inv.invoice_number}` : '');

    let pollTimer = null;
    const stopPoll = () => {
      if (pollTimer) {
        clearInterval(pollTimer);
        pollTimer = null;
      }
    };

    const renderFormState = (backdrop) => {
      const selProv = ready.find((p) => p.provider === selectedProvId) || ready[0];
      const brand = PROVIDER_BRAND[selProv.provider] || PROVIDER_BRAND.mpesa;
      const bodyEl = backdrop.querySelector('.modal-body');
      const footerEl = backdrop.querySelector('.modal-footer');

      bodyEl.innerHTML = `
        <form id="pg-collect-form" style="display:flex;flex-direction:column;gap:14px;">
          ${inv ? `
            <div class="pg-invoice-banner">
              <div>
                <div style="font-size:11px;text-transform:uppercase;font-weight:700;opacity:0.75;">Collecting for Invoice</div>
                <div class="num" style="font-weight:800;font-size:15px;">${ctx.esc(inv.invoice_number)} · ${ctx.esc(inv.contact_name)}</div>
              </div>
              <div class="num" style="font-size:18px;font-weight:800;color:var(--primary);">${ctx.esc(ctx.formatMoney(inv.total_cents))}</div>
            </div>
          ` : ''}

          <div>
            <label class="rs-label" style="margin-bottom:6px;display:block;">Choose Payment Platform</label>
            <div class="pg-modal-prov-row">
              ${ready.map((p) => {
                const pb = PROVIDER_BRAND[p.provider] || PROVIDER_BRAND.mpesa;
                const active = p.provider === selProv.provider;
                return `
                  <button type="button" class="pg-modal-prov-pill ${active ? 'active' : ''}" data-pick-prov="${ctx.esc(p.provider)}">
                    <span>${pb.icon}</span>
                    <span>${ctx.esc(p.short_name)}</span>
                    ${p.simulate_locally ? '<span class="badge badge-sky" style="font-size:9.5px;padding:1px 5px;">Sim</span>' : ''}
                  </button>
                `;
              }).join('')}
            </div>
          </div>

          ${selProv.provider === 'paystack' ? `
            <div class="form-field">
              <label>Paystack Collection Mode</label>
              <select class="select" name="flow" id="pg-collect-flow">
                <option value="checkout_link">Hosted Checkout Link (Cards, M-Pesa, Bank, USSD)</option>
                <option value="stk_push">Direct M-Pesa / Mobile Money Push</option>
              </select>
            </div>
          ` : `<input type="hidden" name="flow" id="pg-collect-flow" value="${selProv.provider === 'mpesa' ? 'stk_push' : 'checkout_link'}" />`}

          <div class="form-grid">
            ${!inv && contacts.length > 0 ? `
              <div class="form-field full">
                <label>Customer (optional quick fill)</label>
                <select class="select" id="pg-contact-pick" name="contact_id">
                  <option value="">— Enter customer manually —</option>
                  ${contacts.map((c) => `<option value="${ctx.esc(c.id)}" data-name="${ctx.esc(c.name)}" data-phone="${ctx.esc(c.phone || '')}" data-email="${ctx.esc(c.email || '')}" ${contact?.id === c.id ? 'selected' : ''}>${ctx.esc(c.name)}${c.phone ? ` (${ctx.esc(c.phone)})` : ''}</option>`).join('')}
                </select>
              </div>
            ` : `<input type="hidden" name="contact_id" value="${ctx.esc(contact?.id || '')}" />`}

            <div class="form-field">
              <label>Amount (${ctx.esc(ctx.state.settings.currency_symbol)}) *</label>
              <input class="input num" type="number" step="0.01" min="0.01" name="amount" required value="${initialAmountCents > 0 ? ctx.centsToInput(initialAmountCents) : ''}" ${inv ? 'readonly' : ''} placeholder="0.00" />
            </div>

            <div class="form-field">
              <label>Customer Name</label>
              <input class="input" name="customer_name" id="pg-c-name" value="${ctx.esc(initialName)}" placeholder="e.g. Wanjiku Kamau" />
            </div>

            <div class="form-field" id="pg-phone-field">
              <label>Customer Phone ${selProv.provider === 'mpesa' ? '(M-Pesa) *' : '(optional)'}</label>
              <input class="input num" name="customer_phone" id="pg-c-phone" ${selProv.provider === 'mpesa' ? 'required' : ''} value="${ctx.esc(initialPhone)}" placeholder="0712345678 or 254712345678" />
            </div>

            <div class="form-field">
              <label>Customer Email ${selProv.provider === 'paystack' || selProv.provider === 'flutterwave' ? '*' : '(optional)'}</label>
              <input class="input" type="email" name="customer_email" id="pg-c-email" ${selProv.provider === 'paystack' || selProv.provider === 'flutterwave' ? 'required' : ''} value="${ctx.esc(initialEmail)}" placeholder="customer@example.com" />
            </div>

            <div class="form-field">
              <label>Account Reference</label>
              <input class="input num" name="account_reference" value="${ctx.esc(initialRef)}" placeholder="e.g. INV-2026-1001" />
            </div>

            <div class="form-field">
              <label>Payment Description</label>
              <input class="input" name="description" value="${ctx.esc(initialDesc)}" placeholder="e.g. Invoice payment" />
            </div>
          </div>

          <div style="font-size:12px;color:var(--text-muted);display:flex;align-items:center;gap:6px;">
            <span>${brand.icon}</span>
            <span>
              ${selProv.provider === 'mpesa'
                ? 'Sends an M-Pesa STK Push directly to the customer’s phone. Once approved, Bizzy records the M-Pesa receipt and settles the account automatically.'
                : `Creates a ${selProv.short_name} payment request (${selProv.environment.toUpperCase()}). On confirmation, Bizzy auto-credits your ${selProv.settlement_account} account.`}
            </span>
          </div>
        </form>
      `;

      footerEl.innerHTML = `
        <button type="button" class="btn btn-secondary" id="pg-collect-cancel">Cancel</button>
        <button type="submit" class="btn btn-primary" form="pg-collect-form" id="pg-collect-submit">
          ${selProv.provider === 'mpesa' ? '📲 Send M-Pesa STK Push' : `⚡ Charge via ${ctx.esc(selProv.short_name)}`}
        </button>
      `;

      document.getElementById('pg-collect-cancel').onclick = () => {
        stopPoll();
        ctx.closeModal();
      };

      bodyEl.querySelectorAll('[data-pick-prov]').forEach((b) => {
        b.onclick = () => {
          selectedProvId = b.dataset.pickProv;
          renderFormState(backdrop);
        };
      });

      document.getElementById('pg-contact-pick')?.addEventListener('change', (e) => {
        const opt = e.target.selectedOptions?.[0];
        if (!opt || !opt.value) return;
        document.getElementById('pg-c-name').value = opt.dataset.name || '';
        document.getElementById('pg-c-phone').value = opt.dataset.phone || '';
        document.getElementById('pg-c-email').value = opt.dataset.email || '';
      });

      document.getElementById('pg-collect-flow')?.addEventListener('change', (e) => {
        const phoneInp = document.getElementById('pg-c-phone');
        const btn = document.getElementById('pg-collect-submit');
        if (e.target.value === 'stk_push') {
          if (phoneInp) phoneInp.required = true;
          if (btn) btn.textContent = '📲 Send Mobile Money Push';
        } else {
          if (phoneInp) phoneInp.required = false;
          if (btn) btn.textContent = `⚡ Generate ${selProv.short_name} Link`;
        }
      });

      document.getElementById('pg-collect-form').onsubmit = async (e) => {
        e.preventDefault();
        const fd = new FormData(e.target);
        const submitBtn = document.getElementById('pg-collect-submit');
        const amount_cents = inv ? inv.total_cents : ctx.parseMoneyToCents(fd.get('amount'));
        if (amount_cents <= 0) {
          ctx.toast('Please enter a valid payment amount.', 'error');
          return;
        }

        submitBtn.disabled = true;
        submitBtn.textContent = selProv.provider === 'mpesa' ? 'Sending STK Push...' : 'Creating payment...';

        try {
          const res = await ctx.api('/payments/collect', {
            method: 'POST',
            body: JSON.stringify({
              provider: selProv.provider,
              flow: fd.get('flow') || undefined,
              amount_cents,
              customer_name: fd.get('customer_name') || '',
              customer_phone: fd.get('customer_phone') || '',
              customer_email: fd.get('customer_email') || '',
              account_reference: fd.get('account_reference') || '',
              description: fd.get('description') || '',
              invoice_id: inv?.id || null,
              contact_id: fd.get('contact_id') || null,
              source_type: inv ? 'invoice' : 'standalone',
              source_id: inv?.id || null,
              auto_reconcile: true,
            }),
          });
          ctx.toast(res.customer_message || 'Payment request initiated!', 'success');
          renderWaitingState(backdrop, res.request, res.customer_message);
        } catch (err) {
          ctx.toast(err.message, 'error');
          submitBtn.disabled = false;
          submitBtn.textContent = selProv.provider === 'mpesa' ? '📲 Send M-Pesa STK Push' : `⚡ Charge via ${selProv.short_name}`;
        }
      };
    };

    const renderWaitingState = (backdrop, req, initialMsg = '') => {
      const bodyEl = backdrop.querySelector('.modal-body');
      const footerEl = backdrop.querySelector('.modal-footer');
      const isPending = req.status === 'pending' || req.status === 'processing';
      const isSuccess = req.status === 'succeeded';
      const brand = PROVIDER_BRAND[req.provider] || PROVIDER_BRAND.mpesa;

      const waMsg = encodeURIComponent(
        `Hi ${req.customer_name || ''}, please complete your payment of ${ctx.formatMoney(req.amount_cents)} (${req.description || req.reference}): ${req.checkout_url}`,
      );

      bodyEl.innerHTML = `
        <div class="pg-live-tracker ${isSuccess ? 'is-success' : isPending ? 'is-pending' : 'is-failed'}">
          <div class="pg-tracker-icon">
            ${isSuccess ? '✅' : isPending ? '<span class="pg-pulse-ring"></span>' + brand.icon : '❌'}
          </div>
          <h3 style="margin:6px 0 4px;font-size:17px;">
            ${isSuccess
              ? 'Payment Confirmed!'
              : isPending
                ? (req.flow === 'stk_push' ? 'Waiting for Customer M-Pesa PIN...' : 'Awaiting Customer Checkout...')
                : `Payment ${req.status.charAt(0).toUpperCase() + req.status.slice(1)}`}
          </h3>
          <p style="margin:0;font-size:13px;color:var(--text-muted);max-width:440px;">
            ${ctx.esc(
              isSuccess
                ? (inv
                    ? `Invoice ${inv.invoice_number} has been automatically marked PAID and credited to your ${req.target_account} ledger.`
                    : `Payment has been automatically recorded in your ${req.target_account} ledger.`)
                : (req.failure_reason || initialMsg || 'Checking gateway status automatically every few seconds...'),
            )}
          </p>

          <div class="pg-tracker-meta">
            <div><span>Reference</span><strong class="num">${ctx.esc(req.reference)}</strong></div>
            <div><span>Amount</span><strong class="num">${ctx.esc(ctx.formatMoney(req.amount_cents))}</strong></div>
            ${req.customer_phone ? `<div><span>Phone</span><strong class="num">${ctx.esc(req.customer_phone)}</strong></div>` : ''}
            ${req.provider_receipt ? `<div><span>Receipt Code</span><strong class="num" style="color:var(--emerald);">${ctx.esc(req.provider_receipt)}</strong></div>` : ''}
          </div>

          ${req.checkout_url && isPending ? `
            <div class="pg-checkout-box">
              <div style="font-size:11.5px;font-weight:700;color:var(--text-muted);margin-bottom:6px;">SHAREABLE CUSTOMER PAYMENT LINK</div>
              <div style="display:flex;gap:6px;flex-wrap:wrap;">
                <input class="input num" readonly value="${ctx.esc(req.checkout_url)}" style="flex:1;min-width:200px;" />
                <button type="button" class="btn btn-secondary btn-sm" id="pg-track-copy">📋 Copy</button>
                <a class="btn btn-primary btn-sm" href="${ctx.esc(req.checkout_url)}" target="_blank" rel="noopener">↗ Open</a>
                <a class="btn btn-secondary btn-sm" href="https://wa.me/${encodeURIComponent((req.customer_phone || '').replace(/\D/g, ''))}?text=${waMsg}" target="_blank" rel="noopener">💬 WhatsApp</a>
              </div>
            </div>
          ` : ''}

          ${isPending && req.simulated ? `
            <div class="pg-sim-controls">
              <div style="font-size:11.5px;font-weight:700;color:var(--primary);margin-bottom:8px;">🧪 SANDBOX SIMULATOR CONTROLS</div>
              <div style="display:flex;gap:8px;justify-content:center;flex-wrap:wrap;">
                <button type="button" class="btn btn-success btn-sm" id="pg-track-sim-ok">✓ Simulate Customer PIN Approved</button>
                <button type="button" class="btn btn-danger btn-sm" id="pg-track-sim-cancel">✕ Simulate Cancelled</button>
              </div>
            </div>
          ` : ''}
        </div>
      `;

      footerEl.innerHTML = `
        ${isPending && !req.simulated ? '<button type="button" class="btn btn-secondary" id="pg-track-verify">↻ Query Gateway Status</button>' : ''}
        <button type="button" class="btn ${isSuccess ? 'btn-primary' : 'btn-secondary'}" id="pg-track-done">${isSuccess ? 'Done' : 'Close'}</button>
      `;

      document.getElementById('pg-track-copy')?.addEventListener('click', () => {
        copyToClipboard(req.checkout_url, ctx, 'Payment link copied!');
      });

      document.getElementById('pg-track-done')?.addEventListener('click', () => {
        stopPoll();
        ctx.closeModal();
        if (opts.onComplete) opts.onComplete(req);
        if (isSuccess) ctx.refreshCurrentRoute({ silent: true });
      });

      document.getElementById('pg-track-verify')?.addEventListener('click', async (ev) => {
        const btn = ev.currentTarget;
        btn.disabled = true;
        btn.textContent = 'Checking...';
        try {
          const res = await ctx.api(`/payments/requests/${req.id}/verify`, { method: 'POST' });
          ctx.toast(res.message || 'Status updated.', res.request.status === 'succeeded' ? 'success' : 'info');
          if (res.request.status !== 'pending' && res.request.status !== 'processing') {
            stopPoll();
            if (res.request.status === 'succeeded') ctx.refreshCurrentRoute({ silent: true });
          }
          renderWaitingState(backdrop, res.request, res.message);
        } catch (err) {
          ctx.toast(err.message, 'error');
          btn.disabled = false;
          btn.textContent = '↻ Query Gateway Status';
        }
      });

      document.getElementById('pg-track-sim-ok')?.addEventListener('click', async () => {
        try {
          stopPoll();
          const res = await ctx.api(`/payments/requests/${req.id}/simulate`, {
            method: 'POST',
            body: JSON.stringify({ outcome: 'succeeded' }),
          });
          ctx.toast(res.message, 'success');
          ctx.refreshCurrentRoute({ silent: true });
          renderWaitingState(backdrop, res.request, res.message);
        } catch (err) { ctx.toast(err.message, 'error'); }
      });

      document.getElementById('pg-track-sim-cancel')?.addEventListener('click', async () => {
        try {
          stopPoll();
          const res = await ctx.api(`/payments/requests/${req.id}/simulate`, {
            method: 'POST',
            body: JSON.stringify({ outcome: 'cancelled' }),
          });
          ctx.toast(res.message);
          renderWaitingState(backdrop, res.request, res.message);
        } catch (err) { ctx.toast(err.message, 'error'); }
      });

      stopPoll();
      if (isPending) {
        pollTimer = setInterval(async () => {
          if (!document.body.contains(backdrop)) {
            stopPoll();
            return;
          }
          try {
            const fresh = await ctx.api(`/payments/requests/${req.id}`);
            if (fresh.status !== req.status || fresh.provider_receipt !== req.provider_receipt) {
              if (fresh.status !== 'pending' && fresh.status !== 'processing') {
                stopPoll();
                if (fresh.status === 'succeeded') {
                  ctx.toast(`Payment confirmed! Ref: ${fresh.provider_receipt || fresh.reference}`, 'success');
                  ctx.refreshCurrentRoute({ silent: true });
                }
              }
              renderWaitingState(backdrop, fresh, initialMsg);
            }
          } catch {
            // ignore transient polling error
          }
        }, 2500);
      }
    };

    ctx.openModal({
      title: inv ? `Collect Payment · ${inv.invoice_number}` : 'Collect Customer Payment',
      bodyHtml: '<div style="padding:12px;">Loading...</div>',
      footerHtml: '<span></span>',
      onMount: (backdrop) => {
        const closeBtn = document.getElementById('modal-close-btn');
        if (closeBtn) {
          const orig = closeBtn.onclick;
          closeBtn.onclick = () => { stopPoll(); if (orig) orig(); };
        }
        renderFormState(backdrop);
      },
    });
  }

  // =========================================================================
  // 3. Inline M-Pesa STK Push inside PoS / Module Payment Pickers
  // =========================================================================

  function enhancePaymentPicker(container, ctx, options = {}) {
    const mode = container.dataset.payMode || 'Cash';
    if (mode !== 'Mpesa' && mode !== 'Split') return;

    const providers = ctx.state.paymentProviders;
    const mpesa = Array.isArray(providers) ? providers.find((p) => p.provider === 'mpesa') : null;
    const fields = container.querySelector('[data-pay-fields]');
    if (!fields) return;

    // Remove any existing inline STK box before re-mounting
    fields.querySelector('.pg-pos-stk-box')?.remove();

    const box = document.createElement('div');
    box.className = 'pg-pos-stk-box';

    if (!mpesa || !mpesa.ready) {
      box.innerHTML = `
        <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;font-size:11.5px;color:var(--text-muted);">
          <span>📲 Want 1-click M-Pesa STK Push right at checkout?</span>
          <button type="button" class="btn btn-ghost btn-sm" data-open-mpesa-cfg style="padding:2px 8px;font-size:11.5px;">Configure M-Pesa →</button>
        </div>
      `;
      fields.appendChild(box);
      box.querySelector('[data-open-mpesa-cfg]')?.addEventListener('click', () => {
        ctx.closeModal?.();
        openGatewaySettingsTab(ctx);
      });
      return;
    }

    let activePoll = null;
    const clearInlinePoll = () => {
      if (activePoll) {
        clearInterval(activePoll);
        activePoll = null;
      }
    };

    box.innerHTML = `
      <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;margin-bottom:6px;">
        <span style="font-size:11px;font-weight:800;color:#15803d;letter-spacing:0.03em;">
          📲 M-PESA STK PUSH ${mpesa.simulate_locally ? '(SANDBOX SIM)' : `(${mpesa.environment.toUpperCase()})`}
        </span>
        <span data-stk-status-pill style="font-size:11px;color:var(--text-muted);">Prompt customer phone</span>
      </div>
      <div style="display:flex;gap:6px;">
        <input class="input num" data-stk-phone value="${ctx.esc(options.customerPhone || '')}" placeholder="Customer phone (e.g. 0712345678)" style="flex:1;padding:6px 9px;font-size:12.5px;" />
        <button type="button" class="btn btn-success btn-sm" data-stk-send style="white-space:nowrap;">Send STK Push</button>
      </div>
      <div data-stk-feedback style="margin-top:6px;font-size:11.5px;display:none;"></div>
    `;
    fields.appendChild(box);

    const phoneEl = box.querySelector('[data-stk-phone]');
    const sendBtn = box.querySelector('[data-stk-send]');
    const statusPill = box.querySelector('[data-stk-status-pill]');
    const feedbackEl = box.querySelector('[data-stk-feedback]');

    const getMpesaAmountCents = () => {
      if (container.dataset.payMode === 'Split') {
        return ctx.parseMoneyToCents(container.querySelector('[data-split-mpesa]')?.value);
      }
      return ctx.parseMoneyToCents(container.querySelector('[data-single-amt]')?.value);
    };

    const handleConfirmed = (req) => {
      clearInlinePoll();
      const codeInput = container.querySelector('[data-mpesa-code]');
      if (codeInput && req.provider_receipt) {
        codeInput.value = req.provider_receipt;
        codeInput.style.borderColor = 'var(--emerald)';
      }
      statusPill.innerHTML = `<span class="badge badge-emerald" style="font-size:10px;padding:1px 6px;">✓ Paid · ${ctx.esc(req.provider_receipt || req.reference)}</span>`;
      feedbackEl.style.display = 'block';
      feedbackEl.innerHTML = `<span style="color:var(--emerald);font-weight:700;">✓ M-Pesa receipt ${ctx.esc(req.provider_receipt || req.reference)} filled automatically — ready to complete checkout!</span>`;
      sendBtn.disabled = false;
      sendBtn.textContent = 'Resend STK';
    };

    const renderPendingControls = (req) => {
      statusPill.innerHTML = '<span class="badge badge-amber" style="font-size:10px;padding:1px 6px;">⏳ Waiting for PIN...</span>';
      feedbackEl.style.display = 'block';
      feedbackEl.innerHTML = `
        <div style="display:flex;align-items:center;gap:6px;flex-wrap:wrap;color:var(--text-muted);">
          <span>Prompt sent to <strong class="num">${ctx.esc(req.customer_phone)}</strong></span>
          ${!req.simulated
            ? '<button type="button" class="btn btn-secondary btn-sm" data-inline-check style="padding:2px 7px;font-size:11px;">↻ Check Status</button>'
            : '<button type="button" class="btn btn-success btn-sm" data-inline-sim-ok style="padding:2px 7px;font-size:11px;">✓ Sim PIN Approved</button><button type="button" class="btn btn-ghost btn-sm" data-inline-sim-fail style="padding:2px 7px;font-size:11px;">✕ Sim Cancel</button>'}
        </div>
      `;

      feedbackEl.querySelector('[data-inline-check]')?.addEventListener('click', async (ev) => {
        ev.currentTarget.disabled = true;
        try {
          const r = await ctx.api(`/payments/requests/${req.id}/verify`, { method: 'POST' });
          if (r.request.status === 'succeeded') handleConfirmed(r.request);
          else if (r.request.status !== 'pending' && r.request.status !== 'processing') {
            clearInlinePoll();
            statusPill.innerHTML = requestStatusBadge(r.request.status);
            feedbackEl.innerHTML = `<span style="color:var(--rose);">${ctx.esc(r.request.failure_reason || r.message)}</span>`;
          } else {
            ctx.toast(r.message || 'Still awaiting customer PIN.');
            ev.currentTarget.disabled = false;
          }
        } catch (err) {
          ctx.toast(err.message, 'error');
          ev.currentTarget.disabled = false;
        }
      });

      feedbackEl.querySelector('[data-inline-sim-ok]')?.addEventListener('click', async () => {
        try {
          const r = await ctx.api(`/payments/requests/${req.id}/simulate`, {
            method: 'POST',
            body: JSON.stringify({ outcome: 'succeeded' }),
          });
          handleConfirmed(r.request);
          ctx.toast(r.message, 'success');
        } catch (err) { ctx.toast(err.message, 'error'); }
      });

      feedbackEl.querySelector('[data-inline-sim-fail]')?.addEventListener('click', async () => {
        try {
          clearInlinePoll();
          const r = await ctx.api(`/payments/requests/${req.id}/simulate`, {
            method: 'POST',
            body: JSON.stringify({ outcome: 'cancelled' }),
          });
          statusPill.innerHTML = requestStatusBadge(r.request.status);
          feedbackEl.innerHTML = `<span style="color:var(--rose);">${ctx.esc(r.request.failure_reason || 'Cancelled')}</span>`;
        } catch (err) { ctx.toast(err.message, 'error'); }
      });
    };

    sendBtn.onclick = async () => {
      const phone = (phoneEl.value || '').trim();
      const amount_cents = getMpesaAmountCents();
      if (!phone) {
        ctx.toast('Enter the customer M-Pesa phone number first.', 'error');
        phoneEl.focus();
        return;
      }
      if (amount_cents <= 0) {
        ctx.toast('M-Pesa payment amount must be greater than zero.', 'error');
        return;
      }

      sendBtn.disabled = true;
      sendBtn.textContent = 'Sending...';
      try {
        const res = await ctx.api('/payments/mpesa/stk-push', {
          method: 'POST',
          body: JSON.stringify({
            phone,
            amount_cents,
            description: options.description || 'PoS Checkout',
            source_type: 'pos',
            auto_reconcile: false,
          }),
        });
        ctx.toast(res.customer_message || 'STK Push sent to customer phone!', 'success');
        renderPendingControls(res.request);
        sendBtn.disabled = false;
        sendBtn.textContent = 'Resend STK';

        clearInlinePoll();
        activePoll = setInterval(async () => {
          if (!document.body.contains(box)) {
            clearInlinePoll();
            return;
          }
          try {
            const fresh = await ctx.api(`/payments/requests/${res.request.id}`);
            if (fresh.status === 'succeeded') {
              handleConfirmed(fresh);
            } else if (fresh.status !== 'pending' && fresh.status !== 'processing') {
              clearInlinePoll();
              statusPill.innerHTML = requestStatusBadge(fresh.status);
              feedbackEl.innerHTML = `<span style="color:var(--rose);">${ctx.esc(fresh.failure_reason || 'Payment not completed')}</span>`;
            }
          } catch {
            // ignore transient polling error
          }
        }, 2500);
      } catch (err) {
        ctx.toast(err.message, 'error');
        sendBtn.disabled = false;
        sendBtn.textContent = 'Send STK Push';
      }
    };
  }

  function openGatewaySettingsTab(ctx) {
    if (window.BizzySettingsUI?.setActiveTab) {
      window.BizzySettingsUI.setActiveTab('payments');
    }
    if (ctx.navigate) ctx.navigate('settings');
    else window.location.hash = '#settings';
  }

  window.BizzyPayments = {
    PROVIDER_BRAND,
    ensureProvidersLoaded,
    isMpesaStkReady,
    getReadyProviders,
    renderIntegrationsTab,
    openCollectModal,
    enhancePaymentPicker,
    openGatewaySettingsTab,
  };
})();
