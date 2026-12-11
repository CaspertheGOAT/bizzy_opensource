(() => {
  'use strict';

  // =========================================================================
  // BIZZY RICH SETTINGS HUB & LIVE WORKSPACE CUSTOMIZATION ENGINE
  // =========================================================================

  const ACCENT_PRESETS = {
    ocean: { name: 'Bizzy Ocean', primary: '#0284c7', secondary: '#06b6d4', deep: '#1d4ed8', hover: '#0369a1' },
    emerald: { name: 'Emerald Forest', primary: '#059669', secondary: '#14b8a6', deep: '#047857', hover: '#047857' },
    indigo: { name: 'Royal Indigo', primary: '#4f46e5', secondary: '#818cf8', deep: '#3730a3', hover: '#4338ca' },
    amber: { name: 'Sunset Amber', primary: '#d97706', secondary: '#f59e0b', deep: '#b45309', hover: '#b45309' },
    crimson: { name: 'Crimson Studio', primary: '#e11d48', secondary: '#fb7185', deep: '#be123c', hover: '#be123c' },
    violet: { name: 'Violet Pulse', primary: '#7c3aed', secondary: '#a855f7', deep: '#6d28d9', hover: '#6d28d9' },
    teal: { name: 'Teal Slate', primary: '#0d9488', secondary: '#2dd4bf', deep: '#0f766e', hover: '#0f766e' },
    obsidian: { name: 'Obsidian Mono', primary: '#334155', secondary: '#64748b', deep: '#0f172a', hover: '#1e293b' },
  };

  const CURRENCY_PRESETS = [
    { code: 'KES', symbol: 'Ksh ', label: 'Kenyan Shilling (Ksh)' },
    { code: 'USD', symbol: '$', label: 'US Dollar ($)' },
    { code: 'EUR', symbol: '€', label: 'Euro (€)' },
    { code: 'GBP', symbol: '£', label: 'British Pound (£)' },
    { code: 'NGN', symbol: '₦', label: 'Nigerian Naira (₦)' },
    { code: 'ZAR', symbol: 'R ', label: 'South African Rand (R)' },
    { code: 'UGX', symbol: 'USh ', label: 'Ugandan Shilling (USh)' },
    { code: 'TZS', symbol: 'TSh ', label: 'Tanzanian Shilling (TSh)' },
    { code: 'INR', symbol: '₹', label: 'Indian Rupee (₹)' },
    { code: 'AED', symbol: 'AED ', label: 'UAE Dirham (AED)' },
    { code: 'CAD', symbol: 'CA$', label: 'Canadian Dollar (CA$)' },
    { code: 'AUD', symbol: 'A$', label: 'Australian Dollar (A$)' },
  ];

  const SETTINGS_TABS = [
    { id: 'identity', label: 'Identity & Banking', icon: '🏢', desc: 'Logo, stamp, company profile, bank & M-Pesa details' },
    { id: 'payments', label: 'Payment Gateways', icon: '🔌', desc: 'M-Pesa STK Push, Paystack, Flutterwave, Stripe & Pesapal API keys' },
    { id: 'appearance', label: 'Appearance & UI', icon: '🎨', desc: 'Themes, accent colors, typography, density & layout' },
    { id: 'finance', label: 'Finance, Tax & Format', icon: '💱', desc: 'Currency formatting, dates, tax rates & doc prefixes' },
    { id: 'operations', label: 'Operations & PoS', icon: '⚡', desc: 'Checkout defaults, inventory alerts & automation' },
    { id: 'documents', label: 'Document Layouts', icon: '📄', desc: 'Active PDF/thermal templates per document type' },
    { id: 'modules', label: 'Industry Modules', icon: '🧩', desc: 'Enable or combine any of the 18 Bizzy apps' },
    { id: 'team', label: 'Team & Security', icon: '👥', desc: 'Users, roles, permissions & password management' },
    { id: 'data', label: 'Data & Portability', icon: '💾', desc: 'Backups, CSV/JSON exports & template bundles' },
  ];

  const uiState = {
    activeTab: 'identity',
    moduleQuery: '',
  };

  function hexToRgba(hex, alpha) {
    const clean = String(hex || '#0284c7').replace('#', '');
    if (clean.length !== 6) return `rgba(2, 132, 199, ${alpha})`;
    const r = parseInt(clean.slice(0, 2), 16);
    const g = parseInt(clean.slice(2, 4), 16);
    const b = parseInt(clean.slice(4, 6), 16);
    return `rgba(${r}, ${g}, ${b}, ${alpha})`;
  }

  function applyWorkspacePreferences(settings) {
    const prefs = settings?.preferences || {};
    const ap = prefs.appearance || {};
    const root = document.documentElement;

    // Theme mode (respect manual localStorage override unless explicitly saved via settings)
    const savedLocalTheme = localStorage.getItem('bizzy_theme');
    if (!savedLocalTheme && ap.theme_mode) {
      if (ap.theme_mode === 'system') {
        const prefersDark = window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches;
        root.setAttribute('data-theme', prefersDark ? 'dark' : 'light');
      } else if (ap.theme_mode === 'dark' || ap.theme_mode === 'light') {
        root.setAttribute('data-theme', ap.theme_mode);
      }
    }

    // Accent palette
    const preset = ACCENT_PRESETS[ap.accent_preset];
    const primary = ap.accent_preset === 'custom' ? (ap.primary_color || '#0284c7') : (preset?.primary || '#0284c7');
    const secondary = ap.accent_preset === 'custom' ? (ap.secondary_color || '#06b6d4') : (preset?.secondary || '#06b6d4');
    const deep = ap.accent_preset === 'custom' ? primary : (preset?.deep || '#1d4ed8');
    const hover = ap.accent_preset === 'custom' ? primary : (preset?.hover || '#0369a1');

    const isDark = root.getAttribute('data-theme') === 'dark';
    root.style.setProperty('--primary', isDark && ap.accent_preset === 'ocean' ? '#22d3ee' : primary);
    root.style.setProperty('--primary-deep', deep);
    root.style.setProperty('--primary-hover', hover);
    root.style.setProperty('--cyan', secondary);
    root.style.setProperty('--sky', primary);
    root.style.setProperty('--primary-soft', hexToRgba(primary, isDark ? 0.18 : 0.12));
    root.style.setProperty('--sky-soft', hexToRgba(primary, isDark ? 0.18 : 0.13));
    root.style.setProperty('--brand-gradient', `linear-gradient(135deg, ${deep} 0%, ${primary} 52%, ${secondary} 100%)`);
    root.style.setProperty('--brand-gradient-hover', `linear-gradient(135deg, ${hover} 0%, ${primary} 52%, ${secondary} 100%)`);

    // Density, Corner Radius, Typography, Sidebar & Animations
    root.setAttribute('data-density', ap.density || 'comfortable');
    root.setAttribute('data-radius', ap.radius || 'balanced');
    root.setAttribute('data-font', ap.font_family || 'system');
    root.setAttribute('data-sidebar', ap.sidebar_style || 'full');
    root.setAttribute('data-compact-tables', ap.compact_tables ? 'true' : 'false');
    root.setAttribute('data-animations', ap.animations_enabled === false ? 'false' : 'true');
  }

  function formatMoneyWithSettings(cents, settings, compact = false) {
    const s = settings || {};
    const loc = s.preferences?.localization || {};
    const sym = s.currency_symbol || '$';
    const pos = loc.currency_position || 'before';
    const decimals = Number.isInteger(loc.decimal_places) ? Math.min(3, Math.max(0, loc.decimal_places)) : 2;
    const fmt = loc.number_format || 'comma_dot';
    const negFmt = loc.negative_format || 'minus';

    const num = Number(cents || 0) / 100;
    const isNeg = num < 0;
    const abs = Math.abs(num);

    let formattedNum;
    if (compact) {
      if (abs >= 1_000_000) formattedNum = `${(abs / 1_000_000).toFixed(1)}M`;
      else if (abs >= 1_000) formattedNum = `${(abs / 1_000).toFixed(1)}k`;
      else formattedNum = abs.toFixed(0);
    } else {
      const fixed = abs.toFixed(decimals);
      const parts = fixed.split('.');
      const sep = fmt === 'dot_comma' ? '.' : fmt === 'space_dot' ? ' ' : ',';
      const decChar = fmt === 'dot_comma' ? ',' : '.';
      const intPart = parts[0].replace(/\B(?=(\d{3})+(?!\d))/g, sep);
      formattedNum = parts.length > 1 ? `${intPart}${decChar}${parts[1]}` : intPart;
    }

    const withCur = pos === 'after' ? `${formattedNum} ${sym.trim()}` : `${sym}${formattedNum}`;
    if (!isNeg) return withCur;
    return negFmt === 'parens' ? `(${withCur})` : `-${withCur}`;
  }

  function formatDateWithSettings(isoDate, settings) {
    if (!isoDate) return '';
    const str = String(isoDate).slice(0, 10);
    const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(str);
    if (!match) return String(isoDate);
    const [, y, m, d] = match;
    const fmt = settings?.preferences?.localization?.date_format || 'YYYY-MM-DD';
    const months = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
    if (fmt === 'DD/MM/YYYY') return `${d}/${m}/${y}`;
    if (fmt === 'MM/DD/YYYY') return `${m}/${d}/${y}`;
    if (fmt === 'DD MMM YYYY') return `${d} ${months[parseInt(m, 10) - 1] || m} ${y}`;
    return `${y}-${m}-${d}`;
  }

  // =========================================================================
  // Render Rich Tabbed Settings Hub
  // =========================================================================

  async function render(root, ctx) {
    const s = ctx.state.settings || {};
    const prefs = s.preferences || {};
    const isAdmin = ctx.state.user?.role === 'admin';
    if (uiState.activeTab === 'documents' && window.BizzyDocStudio) {
      await window.BizzyDocStudio.ensureTemplatesLoaded(ctx);
    }

    const activeMeta = SETTINGS_TABS.find((t) => t.id === uiState.activeTab) || SETTINGS_TABS[0];

    root.innerHTML = `
      <div class="rich-settings-shell">
        <aside class="rich-settings-nav">
          <div class="rich-settings-nav-head">
            <div style="font-size:13px;font-weight:800;">Workspace Settings</div>
            <div style="font-size:11.5px;color:var(--text-muted);">Customize every part of Bizzy</div>
          </div>
          <div class="rich-settings-nav-list">
            ${SETTINGS_TABS.map((t) => `
              <button type="button" class="rich-settings-tab ${uiState.activeTab === t.id ? 'active' : ''}" data-set-tab="${t.id}">
                <span class="rich-settings-tab-icon">${t.icon}</span>
                <div style="min-width:0;flex:1;text-align:left;">
                  <div class="rich-settings-tab-title">${ctx.esc(t.label)}</div>
                  <div class="rich-settings-tab-sub">${ctx.esc(t.desc)}</div>
                </div>
              </button>
            `).join('')}
          </div>
        </aside>

        <section class="rich-settings-panel">
          <div class="rich-settings-banner">
            <div>
              <h2 style="margin:0;font-size:18px;font-weight:800;">${activeMeta.icon} ${ctx.esc(activeMeta.label)}</h2>
              <p style="margin:2px 0 0;font-size:12.5px;color:var(--text-muted);">${ctx.esc(activeMeta.desc)}</p>
            </div>
            ${!isAdmin ? '<span class="badge badge-amber">Read-only (Admin required)</span>' : '<span class="badge badge-emerald">Full Customization Access</span>'}
          </div>
          <div id="rich-settings-body"></div>
        </section>
      </div>
    `;

    root.querySelectorAll('[data-set-tab]').forEach((b) => {
      b.onclick = () => {
        uiState.activeTab = b.dataset.setTab;
        render(root, ctx);
      };
    });

    const body = document.getElementById('rich-settings-body');
    switch (uiState.activeTab) {
      case 'identity': renderIdentityTab(body, s, prefs, isAdmin, ctx, root); break;
      case 'payments': window.BizzyPayments?.renderIntegrationsTab(body, s, isAdmin, ctx, root); break;
      case 'appearance': renderAppearanceTab(body, s, prefs, isAdmin, ctx, root); break;
      case 'finance': renderFinanceTab(body, s, prefs, isAdmin, ctx, root); break;
      case 'operations': renderOperationsTab(body, s, prefs, isAdmin, ctx, root); break;
      case 'documents': renderDocumentsTab(body, s, prefs, isAdmin, ctx, root); break;
      case 'modules': renderModulesTab(body, s, isAdmin, ctx, root); break;
      case 'team': renderTeamTab(body, s, isAdmin, ctx, root); break;
      case 'data': renderDataTab(body, s, prefs, isAdmin, ctx, root); break;
    }
  }

  // ── TAB 1: IDENTITY, LOGOS, STAMP & BANKING ──

  function renderIdentityTab(body, s, prefs, isAdmin, ctx, root) {
    const ident = prefs.identity || {};
    const bank = prefs.banking || {};
    const dis = isAdmin ? '' : 'disabled';
    const hasSig = Boolean(ident.signature_data_url && ident.signature_data_url.startsWith('data:image/'));

    body.innerHTML = `
      <form id="rs-identity-form" style="display:flex;flex-direction:column;gap:18px;">
        <div class="grid-2">
          <div class="card">
            <div class="card-header"><div><h3 class="card-title">Brand Assets</h3><p class="card-subtitle">Logo &amp; authorized signature / stamp shown on generated PDFs</p></div></div>
            <div class="card-body" style="display:flex;flex-direction:column;gap:16px;">
              <div>
                <label class="rs-label">Business Logo</label>
                <div class="logo-upload-row">
                  <img src="${ctx.esc(ctx.businessLogoSrc())}" alt="${ctx.esc(s.company_name)}" class="logo-upload-preview ${ctx.hasCustomLogo() ? 'is-custom' : ''}" id="rs-logo-preview" />
                  <div style="flex:1;">
                    ${isAdmin ? `
                      <div style="display:flex;gap:8px;flex-wrap:wrap;">
                        <button type="button" class="btn btn-secondary btn-sm" id="rs-logo-upload">${ctx.hasCustomLogo() ? 'Change Logo' : 'Upload Logo'}</button>
                        ${ctx.hasCustomLogo() ? '<button type="button" class="btn btn-ghost btn-sm" id="rs-logo-remove">Remove</button>' : ''}
                      </div>
                      <div class="rs-hint">PNG, JPG, WebP · Shown in navbars, invoices, receipts &amp; waybills</div>
                    ` : ''}
                  </div>
                  <input type="file" id="rs-logo-file" accept="image/png,image/jpeg,image/webp,image/gif" style="display:none;" />
                </div>
              </div>

              <div style="padding-top:12px;border-top:1px solid var(--border);">
                <label class="rs-label">Authorized Signature / Company Stamp</label>
                <div class="logo-upload-row">
                  <div class="rs-sig-preview-box" id="rs-sig-preview">
                    ${hasSig ? `<img src="${ctx.esc(ident.signature_data_url)}" alt="Signature" style="max-width:100%;max-height:100%;object-fit:contain;" />` : '<span style="font-size:11px;color:var(--text-soft);">No stamp</span>'}
                  </div>
                  <div style="flex:1;">
                    ${isAdmin ? `
                      <div style="display:flex;gap:8px;flex-wrap:wrap;">
                        <button type="button" class="btn btn-secondary btn-sm" id="rs-sig-upload">${hasSig ? 'Change Stamp / Signature' : 'Upload Stamp / Signature'}</button>
                        ${hasSig ? '<button type="button" class="btn btn-ghost btn-sm" id="rs-sig-remove">Remove</button>' : ''}
                      </div>
                      <div class="rs-hint">Appears automatically in Signature blocks on Invoices, Quotes &amp; Payslips</div>
                    ` : ''}
                  </div>
                  <input type="file" id="rs-sig-file" accept="image/png,image/jpeg,image/webp,image/gif" style="display:none;" />
                </div>
                <div class="form-field" style="margin-top:10px;">
                  <label>Default Signature Caption</label>
                  <input class="input" name="signature_label" value="${ctx.esc(ident.signature_label || 'Authorized Signature')}" ${dis} />
                </div>
              </div>
            </div>
          </div>

          <div class="card">
            <div class="card-header"><div><h3 class="card-title">Company Profile &amp; Contact</h3><p class="card-subtitle">Official business registration and contact info</p></div></div>
            <div class="card-body">
              <div class="form-grid">
                <div class="form-field full"><label>Display / Trading Name *</label><input class="input" name="company_name" required value="${ctx.esc(s.company_name || '')}" ${dis} /></div>
                <div class="form-field"><label>Registered Legal Name</label><input class="input" name="legal_name" value="${ctx.esc(ident.legal_name || '')}" placeholder="e.g. Acme Holdings Ltd" ${dis} /></div>
                <div class="form-field"><label>Registration / Inc. No.</label><input class="input" name="registration_number" value="${ctx.esc(ident.registration_number || '')}" placeholder="PVT-XXXXX" ${dis} /></div>
                <div class="form-field full"><label>Tagline / Slogan</label><input class="input" name="tagline" value="${ctx.esc(s.tagline || '')}" ${dis} /></div>
                <div class="form-field"><label>Tax / VAT / PIN ID</label><input class="input" name="tax_id" value="${ctx.esc(s.tax_id || '')}" ${dis} /></div>
                <div class="form-field"><label>Website</label><input class="input" name="website" value="${ctx.esc(ident.website || '')}" placeholder="https://..." ${dis} /></div>
                <div class="form-field"><label>Email</label><input class="input" name="email" value="${ctx.esc(s.email || '')}" ${dis} /></div>
                <div class="form-field"><label>Phone</label><input class="input" name="phone" value="${ctx.esc(s.phone || '')}" ${dis} /></div>
                <div class="form-field"><label>WhatsApp / Support Line</label><input class="input" name="whatsapp" value="${ctx.esc(ident.whatsapp || '')}" ${dis} /></div>
                <div class="form-field"><label>City</label><input class="input" name="city" value="${ctx.esc(ident.city || '')}" ${dis} /></div>
                <div class="form-field"><label>Country</label><input class="input" name="country" value="${ctx.esc(ident.country || '')}" ${dis} /></div>
                <div class="form-field"><label>Street / Physical Address</label><input class="input" name="address" value="${ctx.esc(s.address || '')}" ${dis} /></div>
              </div>
            </div>
          </div>
        </div>

        <div class="card">
          <div class="card-header" style="flex-wrap:wrap;gap:10px;">
            <div><h3 class="card-title">Bank &amp; Mobile Money Payment Details</h3><p class="card-subtitle">Automatically injected into Payment Instruction blocks on Invoices, Quotations &amp; Receipts</p></div>
            <button type="button" class="btn btn-secondary btn-sm" id="rs-goto-pg-tab">🔌 Configure M-Pesa STK &amp; Gateways →</button>
          </div>
          <div class="card-body">
            <div class="form-grid" style="grid-template-columns:repeat(3,minmax(0,1fr));">
              <div class="form-field"><label>Bank Name</label><input class="input" name="bank_name" value="${ctx.esc(bank.bank_name || '')}" placeholder="e.g. KCB / Equity / Chase" ${dis} /></div>
              <div class="form-field"><label>Account Name</label><input class="input" name="account_name" value="${ctx.esc(bank.account_name || '')}" ${dis} /></div>
              <div class="form-field"><label>Account Number / IBAN</label><input class="input num" name="account_number" value="${ctx.esc(bank.account_number || '')}" ${dis} /></div>
              <div class="form-field"><label>Branch / Routing Code</label><input class="input" name="branch_code" value="${ctx.esc(bank.branch_code || '')}" ${dis} /></div>
              <div class="form-field"><label>SWIFT / BIC Code</label><input class="input" name="swift_code" value="${ctx.esc(bank.swift_code || '')}" ${dis} /></div>
              <div class="form-field"><label>M-Pesa Paybill Number</label><input class="input num" name="mpesa_paybill" value="${ctx.esc(bank.mpesa_paybill || '')}" placeholder="e.g. 522522" ${dis} /></div>
              <div class="form-field"><label>M-Pesa Buy Goods Till</label><input class="input num" name="mpesa_till" value="${ctx.esc(bank.mpesa_till || '')}" placeholder="e.g. 901234" ${dis} /></div>
              <div class="form-field"><label>M-Pesa Account Reference</label><input class="input" name="mpesa_account_ref" value="${ctx.esc(bank.mpesa_account_ref || '')}" placeholder="e.g. Invoice No." ${dis} /></div>
              <div class="form-field full" style="grid-column:1/-1;"><label>Extra Payment Instructions</label><textarea class="textarea" rows="2" name="payment_instructions" placeholder="e.g. Please share payment confirmation via WhatsApp or email." ${dis}>${ctx.esc(bank.payment_instructions || '')}</textarea></div>
            </div>
            ${isAdmin ? '<div style="display:flex;justify-content:flex-end;margin-top:16px;"><button class="btn btn-primary" type="submit">Save Identity &amp; Banking Details</button></div>' : ''}
          </div>
        </div>
      </form>
    `;

    document.getElementById('rs-goto-pg-tab')?.addEventListener('click', () => {
      uiState.activeTab = 'payments';
      render(root, ctx);
    });

    if (!isAdmin) return;

    const uploadLogo = document.getElementById('rs-logo-file');
    document.getElementById('rs-logo-upload')?.addEventListener('click', () => uploadLogo.click());
    uploadLogo?.addEventListener('change', async (e) => {
      const f = e.target.files?.[0];
      if (!f) return;
      try {
        const dataUrl = await ctx.readLogoFileToDataUrl(f);
        ctx.state.settings = await ctx.api('/settings', {
          method: 'PUT',
          body: JSON.stringify({ ...buildBaseSettingsPayload(ctx.state.settings), logo_data_url: dataUrl }),
        });
        ctx.toast('Business logo updated!', 'success');
        ctx.render();
      } catch (err) { ctx.toast(err.message, 'error'); }
    });
    document.getElementById('rs-logo-remove')?.addEventListener('click', async () => {
      try {
        ctx.state.settings = await ctx.api('/settings', {
          method: 'PUT',
          body: JSON.stringify({ ...buildBaseSettingsPayload(ctx.state.settings), logo_data_url: '' }),
        });
        ctx.toast('Business logo removed.');
        ctx.render();
      } catch (err) { ctx.toast(err.message, 'error'); }
    });

    const uploadSig = document.getElementById('rs-sig-file');
    document.getElementById('rs-sig-upload')?.addEventListener('click', () => uploadSig.click());
    uploadSig?.addEventListener('change', async (e) => {
      const f = e.target.files?.[0];
      if (!f) return;
      try {
        const dataUrl = await ctx.readLogoFileToDataUrl(f);
        ctx.state.settings = await ctx.api('/settings/preferences', {
          method: 'PUT',
          body: JSON.stringify({ identity: { signature_data_url: dataUrl } }),
        });
        ctx.toast('Authorized stamp / signature saved!', 'success');
        render(root, ctx);
      } catch (err) { ctx.toast(err.message, 'error'); }
    });
    document.getElementById('rs-sig-remove')?.addEventListener('click', async () => {
      try {
        ctx.state.settings = await ctx.api('/settings/preferences', {
          method: 'PUT',
          body: JSON.stringify({ identity: { signature_data_url: '' } }),
        });
        ctx.toast('Stamp / signature removed.');
        render(root, ctx);
      } catch (err) { ctx.toast(err.message, 'error'); }
    });

    document.getElementById('rs-identity-form').onsubmit = async (e) => {
      e.preventDefault();
      const fd = new FormData(e.target);
      try {
        ctx.state.settings = await ctx.api('/settings', {
          method: 'PUT',
          body: JSON.stringify({
            ...buildBaseSettingsPayload(ctx.state.settings),
            company_name: fd.get('company_name'),
            tagline: fd.get('tagline'),
            email: fd.get('email'),
            phone: fd.get('phone'),
            address: fd.get('address'),
            tax_id: fd.get('tax_id'),
            preferences: {
              identity: {
                legal_name: fd.get('legal_name'),
                registration_number: fd.get('registration_number'),
                website: fd.get('website'),
                whatsapp: fd.get('whatsapp'),
                city: fd.get('city'),
                country: fd.get('country'),
                signature_label: fd.get('signature_label'),
              },
              banking: {
                bank_name: fd.get('bank_name'),
                account_name: fd.get('account_name'),
                account_number: fd.get('account_number'),
                branch_code: fd.get('branch_code'),
                swift_code: fd.get('swift_code'),
                mpesa_paybill: fd.get('mpesa_paybill'),
                mpesa_till: fd.get('mpesa_till'),
                mpesa_account_ref: fd.get('mpesa_account_ref'),
                payment_instructions: fd.get('payment_instructions'),
              },
            },
          }),
        });
        ctx.toast('Business identity & banking details saved!', 'success');
        ctx.render();
      } catch (err) { ctx.toast(err.message, 'error'); }
    };
  }

  // ── TAB 2: APPEARANCE, BRAND THEME & WORKSPACE UI ──

  function renderAppearanceTab(body, s, prefs, isAdmin, ctx, root) {
    const ap = prefs.appearance || {};
    const dis = isAdmin ? '' : 'disabled';

    body.innerHTML = `
      <form id="rs-appearance-form" style="display:flex;flex-direction:column;gap:18px;">
        <div class="card">
          <div class="card-header"><div><h3 class="card-title">Color Theme &amp; Brand Palette</h3><p class="card-subtitle">Click any theme to preview live across the entire Bizzy workspace</p></div></div>
          <div class="card-body" style="display:flex;flex-direction:column;gap:16px;">
            <div class="rs-swatch-grid">
              ${Object.entries(ACCENT_PRESETS).map(([key, p]) => `
                <label class="rs-swatch-card ${(ap.accent_preset || 'ocean') === key ? 'active' : ''}">
                  <input type="radio" name="accent_preset" value="${key}" ${(ap.accent_preset || 'ocean') === key ? 'checked' : ''} ${dis} />
                  <span class="rs-swatch-dot" style="background:linear-gradient(135deg,${p.deep},${p.primary},${p.secondary});"></span>
                  <span style="font-weight:700;font-size:12.5px;">${ctx.esc(p.name)}</span>
                </label>
              `).join('')}
              <label class="rs-swatch-card ${ap.accent_preset === 'custom' ? 'active' : ''}">
                <input type="radio" name="accent_preset" value="custom" ${ap.accent_preset === 'custom' ? 'checked' : ''} ${dis} />
                <span class="rs-swatch-dot" style="background:conic-gradient(#e11d48,#f59e0b,#10b981,#0284c7,#7c3aed,#e11d48);"></span>
                <span style="font-weight:700;font-size:12.5px;">Custom Colors</span>
              </label>
            </div>

            <div class="form-grid" style="grid-template-columns:repeat(3,minmax(0,1fr));">
              <div class="form-field">
                <label>Theme Mode</label>
                <select class="select" name="theme_mode" ${dis}>
                  <option value="system" ${ap.theme_mode === 'system' ? 'selected' : ''}>System Auto</option>
                  <option value="light" ${ap.theme_mode === 'light' ? 'selected' : ''}>Light Mode</option>
                  <option value="dark" ${ap.theme_mode === 'dark' ? 'selected' : ''}>Dark Mode</option>
                </select>
              </div>
              <div class="form-field">
                <label>Custom Primary Hex</label>
                <input type="color" class="input" name="primary_color" value="${ap.primary_color || '#0284c7'}" style="height:38px;padding:4px;" ${dis} />
              </div>
              <div class="form-field">
                <label>Custom Secondary Hex</label>
                <input type="color" class="input" name="secondary_color" value="${ap.secondary_color || '#06b6d4'}" style="height:38px;padding:4px;" ${dis} />
              </div>
            </div>
          </div>
        </div>

        <div class="grid-2">
          <div class="card">
            <div class="card-header"><div><h3 class="card-title">Typography, Density &amp; Shape</h3><p class="card-subtitle">Tailor spacing, corners, and fonts to your taste</p></div></div>
            <div class="card-body">
              <div class="form-grid">
                <div class="form-field">
                  <label>Interface Density</label>
                  <select class="select" name="density" ${dis}>
                    <option value="compact" ${ap.density === 'compact' ? 'selected' : ''}>Compact (High Information)</option>
                    <option value="comfortable" ${(ap.density || 'comfortable') === 'comfortable' ? 'selected' : ''}>Comfortable (Balanced)</option>
                    <option value="spacious" ${ap.density === 'spacious' ? 'selected' : ''}>Spacious (Touch Friendly)</option>
                  </select>
                </div>
                <div class="form-field">
                  <label>Corner Roundness</label>
                  <select class="select" name="radius" ${dis}>
                    <option value="sharp" ${ap.radius === 'sharp' ? 'selected' : ''}>Sharp &amp; Crisp (4px)</option>
                    <option value="balanced" ${(ap.radius || 'balanced') === 'balanced' ? 'selected' : ''}>Balanced (10px)</option>
                    <option value="rounded" ${ap.radius === 'rounded' ? 'selected' : ''}>Soft Rounded (16px)</option>
                  </select>
                </div>
                <div class="form-field full">
                  <label>Workspace Font Style</label>
                  <select class="select" name="font_family" ${dis}>
                    <option value="system" ${(ap.font_family || 'system') === 'system' ? 'selected' : ''}>System UI (Default Crisp Sans)</option>
                    <option value="geometric" ${ap.font_family === 'geometric' ? 'selected' : ''}>Geometric Modern Sans</option>
                    <option value="serif" ${ap.font_family === 'serif' ? 'selected' : ''}>Executive Classic Serif</option>
                    <option value="mono" ${ap.font_family === 'mono' ? 'selected' : ''}>Technical Monospace</option>
                  </select>
                </div>
                <div class="form-field full">
                  <label>Sidebar Width</label>
                  <select class="select" name="sidebar_style" ${dis}>
                    <option value="full" ${(ap.sidebar_style || 'full') === 'full' ? 'selected' : ''}>Standard Sidebar (256px)</option>
                    <option value="slim" ${ap.sidebar_style === 'slim' ? 'selected' : ''}>Slim Compact Sidebar (216px)</option>
                  </select>
                </div>
              </div>
            </div>
          </div>

          <div class="card">
            <div class="card-header"><div><h3 class="card-title">Navigation &amp; Shell Controls</h3><p class="card-subtitle">Control landing screen, topbar buttons &amp; visual polish</p></div></div>
            <div class="card-body" style="display:flex;flex-direction:column;gap:12px;">
              <div class="form-field">
                <label>Default Landing Page on Login</label>
                <select class="select" name="default_landing" ${dis}>
                  <option value="apps" ${(ap.default_landing || 'apps') === 'apps' ? 'selected' : ''}>App Switcher (All Apps Home)</option>
                  <option value="dashboard" ${ap.default_landing === 'dashboard' ? 'selected' : ''}>Financial Dashboard</option>
                  <option value="primary_module" ${ap.default_landing === 'primary_module' ? 'selected' : ''}>Primary Industry Module</option>
                  <option value="invoices" ${ap.default_landing === 'invoices' ? 'selected' : ''}>Invoices &amp; Billing</option>
                  <option value="transactions" ${ap.default_landing === 'transactions' ? 'selected' : ''}>Money &amp; Ledger</option>
                  <option value="doc_studio" ${ap.default_landing === 'doc_studio' ? 'selected' : ''}>Document Studio</option>
                </select>
              </div>
              <label class="rs-toggle-row"><input type="checkbox" name="show_quick_actions" ${ap.show_quick_actions !== false ? 'checked' : ''} ${dis} /> <div><strong>Show Topbar Quick Actions</strong><span>Move Money, + Expense, and + New Invoice shortcuts</span></div></label>
              <label class="rs-toggle-row"><input type="checkbox" name="show_live_badge" ${ap.show_live_badge !== false ? 'checked' : ''} ${dis} /> <div><strong>Show Live DB Sync Indicator</strong><span>Green pulsing real-time connection status pill</span></div></label>
              <label class="rs-toggle-row"><input type="checkbox" name="compact_tables" ${ap.compact_tables ? 'checked' : ''} ${dis} /> <div><strong>Dense Data Tables</strong><span>Tighter vertical padding to fit more rows per screen</span></div></label>
              <label class="rs-toggle-row"><input type="checkbox" name="animations_enabled" ${ap.animations_enabled !== false ? 'checked' : ''} ${dis} /> <div><strong>UI Motion &amp; Transitions</strong><span>Disable for reduced motion / maximum snappy feel</span></div></label>
            </div>
          </div>
        </div>

        ${isAdmin ? '<div style="display:flex;justify-content:flex-end;gap:10px;"><button class="btn btn-primary" type="submit">Save Appearance Preferences</button></div>' : ''}
      </form>
    `;

    if (!isAdmin) return;

    const form = document.getElementById('rs-appearance-form');
    const readApFromForm = () => {
      const fd = new FormData(form);
      return {
        accent_preset: String(fd.get('accent_preset') || 'ocean'),
        theme_mode: String(fd.get('theme_mode') || 'system'),
        primary_color: String(fd.get('primary_color') || '#0284c7'),
        secondary_color: String(fd.get('secondary_color') || '#06b6d4'),
        density: String(fd.get('density') || 'comfortable'),
        radius: String(fd.get('radius') || 'balanced'),
        font_family: String(fd.get('font_family') || 'system'),
        sidebar_style: String(fd.get('sidebar_style') || 'full'),
        default_landing: String(fd.get('default_landing') || 'apps'),
        show_quick_actions: form.querySelector('[name="show_quick_actions"]').checked,
        show_live_badge: form.querySelector('[name="show_live_badge"]').checked,
        compact_tables: form.querySelector('[name="compact_tables"]').checked,
        animations_enabled: form.querySelector('[name="animations_enabled"]').checked,
      };
    };

    // Instant live preview as the user adjusts appearance controls!
    form.addEventListener('change', () => {
      const previewAp = readApFromForm();
      if (previewAp.theme_mode === 'light' || previewAp.theme_mode === 'dark') {
        localStorage.setItem('bizzy_theme', previewAp.theme_mode);
        document.documentElement.setAttribute('data-theme', previewAp.theme_mode);
      } else {
        localStorage.removeItem('bizzy_theme');
      }
      form.querySelectorAll('.rs-swatch-card').forEach((card) => {
        const inp = card.querySelector('input');
        card.classList.toggle('active', inp.checked);
      });
      applyWorkspacePreferences({
        ...ctx.state.settings,
        preferences: { ...(ctx.state.settings.preferences || {}), appearance: previewAp },
      });
    });

    form.onsubmit = async (e) => {
      e.preventDefault();
      const appearance = readApFromForm();
      try {
        ctx.state.settings = await ctx.api('/settings/preferences', {
          method: 'PUT',
          body: JSON.stringify({ appearance }),
        });
        applyWorkspacePreferences(ctx.state.settings);
        ctx.toast('Workspace appearance saved!', 'success');
        ctx.render();
      } catch (err) { ctx.toast(err.message, 'error'); }
    };
  }

  // ── TAB 3: FINANCE, CURRENCY, LOCALIZATION, TAX & NUMBERING ──

  function renderFinanceTab(body, s, prefs, isAdmin, ctx, root) {
    const loc = prefs.localization || {};
    const tax = prefs.tax || {};
    const num = prefs.numbering || {};
    const dis = isAdmin ? '' : 'disabled';
    const taxRates = Array.isArray(tax.tax_rates) ? tax.tax_rates : [];
    const months = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];

    body.innerHTML = `
      <form id="rs-finance-form" style="display:flex;flex-direction:column;gap:18px;">
        <div class="rs-live-format-banner" id="rs-format-preview">
          <div>
            <div style="font-size:11px;text-transform:uppercase;letter-spacing:0.06em;opacity:0.8;font-weight:700;">Live Formatting Preview</div>
            <div class="num" style="font-size:17px;font-weight:800;margin-top:2px;">
              ${ctx.esc(formatMoneyWithSettings(123456700, s))} &nbsp;·&nbsp; Negative: ${ctx.esc(formatMoneyWithSettings(-45000, s))} &nbsp;·&nbsp; Date: ${ctx.esc(formatDateWithSettings(ctx.todayIso(), s))}
            </div>
          </div>
          <span class="badge badge-sky">${ctx.esc(s.currency_code || 'USD')} · ${ctx.esc(tax.tax_label || 'Tax')} ${s.default_tax_rate || 0}%</span>
        </div>

        <div class="grid-2">
          <div class="card">
            <div class="card-header"><div><h3 class="card-title">Currency &amp; Number Formatting</h3><p class="card-subtitle">Controls every KPI, table, chart &amp; printed document</p></div></div>
            <div class="card-body">
              <div class="form-grid">
                <div class="form-field full">
                  <label>Quick Currency Preset</label>
                  <select class="select" id="rs-currency-preset" ${dis}>
                    <option value="">— Pick a currency preset —</option>
                    ${CURRENCY_PRESETS.map((c) => `<option value="${c.code}|${c.symbol}" ${s.currency_code === c.code ? 'selected' : ''}>${ctx.esc(c.label)}</option>`).join('')}
                  </select>
                </div>
                <div class="form-field"><label>Currency Code</label><input class="input" name="currency_code" id="rs-cur-code" value="${ctx.esc(s.currency_code || 'USD')}" ${dis} /></div>
                <div class="form-field"><label>Currency Symbol</label><input class="input" name="currency_symbol" id="rs-cur-sym" value="${ctx.esc(s.currency_symbol || '$')}" ${dis} /></div>
                <div class="form-field">
                  <label>Symbol Position</label>
                  <select class="select" name="currency_position" ${dis}>
                    <option value="before" ${(loc.currency_position || 'before') === 'before' ? 'selected' : ''}>Before amount ($1,234.56)</option>
                    <option value="after" ${loc.currency_position === 'after' ? 'selected' : ''}>After amount (1,234.56 $)</option>
                  </select>
                </div>
                <div class="form-field">
                  <label>Decimal Places</label>
                  <select class="select" name="decimal_places" ${dis}>
                    <option value="0" ${loc.decimal_places === 0 ? 'selected' : ''}>0 decimals (1,235)</option>
                    <option value="2" ${(loc.decimal_places ?? 2) === 2 ? 'selected' : ''}>2 decimals (1,234.56)</option>
                    <option value="3" ${loc.decimal_places === 3 ? 'selected' : ''}>3 decimals (1,234.560)</option>
                  </select>
                </div>
                <div class="form-field">
                  <label>Number Grouping</label>
                  <select class="select" name="number_format" ${dis}>
                    <option value="comma_dot" ${(loc.number_format || 'comma_dot') === 'comma_dot' ? 'selected' : ''}>1,234,567.89 (US / UK / KE)</option>
                    <option value="dot_comma" ${loc.number_format === 'dot_comma' ? 'selected' : ''}>1.234.567,89 (EU)</option>
                    <option value="space_dot" ${loc.number_format === 'space_dot' ? 'selected' : ''}>1 234 567.89 (ISO / ZA)</option>
                  </select>
                </div>
                <div class="form-field">
                  <label>Negative Display</label>
                  <select class="select" name="negative_format" ${dis}>
                    <option value="minus" ${(loc.negative_format || 'minus') === 'minus' ? 'selected' : ''}>Minus sign (-$450.00)</option>
                    <option value="parens" ${loc.negative_format === 'parens' ? 'selected' : ''}>Accounting ($450.00)</option>
                  </select>
                </div>
              </div>
            </div>
          </div>

          <div class="card">
            <div class="card-header"><div><h3 class="card-title">Date, Calendar &amp; Fiscal Year</h3><p class="card-subtitle">Regional formatting and reporting windows</p></div></div>
            <div class="card-body">
              <div class="form-grid">
                <div class="form-field">
                  <label>Date Format</label>
                  <select class="select" name="date_format" ${dis}>
                    <option value="YYYY-MM-DD" ${(loc.date_format || 'YYYY-MM-DD') === 'YYYY-MM-DD' ? 'selected' : ''}>YYYY-MM-DD (2026-12-06)</option>
                    <option value="DD/MM/YYYY" ${loc.date_format === 'DD/MM/YYYY' ? 'selected' : ''}>DD/MM/YYYY (06/12/2026)</option>
                    <option value="MM/DD/YYYY" ${loc.date_format === 'MM/DD/YYYY' ? 'selected' : ''}>MM/DD/YYYY (12/06/2026)</option>
                    <option value="DD MMM YYYY" ${loc.date_format === 'DD MMM YYYY' ? 'selected' : ''}>DD MMM YYYY (06 Dec 2026)</option>
                  </select>
                </div>
                <div class="form-field">
                  <label>Time Format</label>
                  <select class="select" name="time_format" ${dis}>
                    <option value="24h" ${(loc.time_format || '24h') === '24h' ? 'selected' : ''}>24-Hour (14:30)</option>
                    <option value="12h" ${loc.time_format === '12h' ? 'selected' : ''}>12-Hour (2:30 PM)</option>
                  </select>
                </div>
                <div class="form-field">
                  <label>Week Starts On</label>
                  <select class="select" name="week_start" ${dis}>
                    <option value="monday" ${(loc.week_start || 'monday') === 'monday' ? 'selected' : ''}>Monday</option>
                    <option value="sunday" ${loc.week_start === 'sunday' ? 'selected' : ''}>Sunday</option>
                    <option value="saturday" ${loc.week_start === 'saturday' ? 'selected' : ''}>Saturday</option>
                  </select>
                </div>
                <div class="form-field">
                  <label>Fiscal Year Start Month</label>
                  <select class="select" name="fiscal_year_start_month" ${dis}>
                    ${months.map((m, i) => `<option value="${i + 1}" ${(s.fiscal_year_start_month || 1) === i + 1 ? 'selected' : ''}>${m}</option>`).join('')}
                  </select>
                </div>
                <div class="form-field">
                  <label>Default Dashboard Period</label>
                  <select class="select" name="default_period" ${dis}>
                    <option value="this_month" ${loc.default_period === 'this_month' ? 'selected' : ''}>This Month</option>
                    <option value="last_3_months" ${loc.default_period === 'last_3_months' ? 'selected' : ''}>Last 3 Months</option>
                    <option value="last_6_months" ${(loc.default_period || 'last_6_months') === 'last_6_months' ? 'selected' : ''}>Last 6 Months</option>
                    <option value="this_year" ${loc.default_period === 'this_year' ? 'selected' : ''}>This Year</option>
                    <option value="all_time" ${loc.default_period === 'all_time' ? 'selected' : ''}>All Time</option>
                  </select>
                </div>
                <div class="form-field">
                  <label>Timezone Label</label>
                  <input class="input" name="timezone" value="${ctx.esc(loc.timezone || 'UTC')}" placeholder="e.g. Africa/Nairobi" ${dis} />
                </div>
              </div>
            </div>
          </div>
        </div>

        <div class="grid-2">
          <div class="card">
            <div class="card-header"><div><h3 class="card-title">Tax Configuration</h3><p class="card-subtitle">Tax naming, default rate &amp; custom tax presets</p></div></div>
            <div class="card-body" style="display:flex;flex-direction:column;gap:12px;">
              <div class="form-grid">
                <div class="form-field"><label>Tax Label</label><input class="input" name="tax_label" value="${ctx.esc(tax.tax_label || 'Tax')}" placeholder="VAT / GST / Tax" ${dis} /></div>
                <div class="form-field"><label>Default Tax Rate (%)</label><input class="input num" type="number" step="0.1" min="0" max="100" name="default_tax_rate" value="${s.default_tax_rate ?? 0}" ${dis} /></div>
                <div class="form-field full">
                  <label>Tax Pricing Mode</label>
                  <select class="select" name="tax_mode" ${dis}>
                    <option value="exclusive" ${(tax.tax_mode || 'exclusive') === 'exclusive' ? 'selected' : ''}>Tax Exclusive (added on top of item prices)</option>
                    <option value="inclusive" ${tax.tax_mode === 'inclusive' ? 'selected' : ''}>Tax Inclusive (prices already include tax)</option>
                  </select>
                </div>
              </div>
              <label class="rs-toggle-row"><input type="checkbox" name="show_tax_breakdown" ${tax.show_tax_breakdown !== false ? 'checked' : ''} ${dis} /> <div><strong>Show Tax Breakdown on Documents</strong><span>Display separate tax line in invoice &amp; receipt totals</span></div></label>
              <div>
                <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:6px;">
                  <label class="rs-label" style="margin:0;">Named Tax Rates</label>
                  ${isAdmin ? '<button type="button" class="btn btn-secondary btn-sm" id="rs-add-tax-rate">+ Add Rate</button>' : ''}
                </div>
                <div id="rs-tax-rates-list" style="display:flex;flex-direction:column;gap:6px;">
                  ${taxRates.map((tr, i) => `
                    <div class="rs-tax-row" data-tax-idx="${i}">
                      <input class="input" data-tr-name value="${ctx.esc(tr.name)}" placeholder="e.g. Standard VAT" ${dis} />
                      <input class="input num" data-tr-rate type="number" step="0.1" min="0" max="100" value="${tr.rate}" style="width:90px;" ${dis} />
                      <span style="font-size:12px;color:var(--text-muted);">%</span>
                      ${isAdmin ? `<button type="button" class="btn btn-ghost btn-sm" data-del-tr="${i}">✕</button>` : ''}
                    </div>
                  `).join('')}
                </div>
              </div>
            </div>
          </div>

          <div class="card">
            <div class="card-header"><div><h3 class="card-title">Document Prefixes &amp; Default Notes</h3><p class="card-subtitle">Customize numbering prefixes, payment terms &amp; print footers</p></div></div>
            <div class="card-body">
              <div class="form-grid">
                <div class="form-field"><label>Invoice Prefix</label><input class="input" name="invoice_prefix" value="${ctx.esc(s.invoice_prefix || 'INV')}" ${dis} /></div>
                <div class="form-field"><label>Receipt Prefix</label><input class="input" name="receipt_prefix" value="${ctx.esc(num.receipt_prefix || 'RCP')}" ${dis} /></div>
                <div class="form-field"><label>Quotation Prefix</label><input class="input" name="quotation_prefix" value="${ctx.esc(num.quotation_prefix || 'QUO')}" ${dis} /></div>
                <div class="form-field"><label>Waybill Prefix</label><input class="input" name="waybill_prefix" value="${ctx.esc(num.waybill_prefix || 'BZY-COU')}" ${dis} /></div>
                <div class="form-field"><label>Payment Terms (days)</label><input class="input num" type="number" min="0" max="365" name="payment_terms_days" value="${s.payment_terms_days ?? 30}" ${dis} /></div>
                <div class="form-field">
                  <label>Default New Invoice Status</label>
                  <select class="select" name="default_invoice_status" ${dis}>
                    <option value="sent" ${(num.default_invoice_status || 'sent') === 'sent' ? 'selected' : ''}>Sent (Active)</option>
                    <option value="draft" ${num.default_invoice_status === 'draft' ? 'selected' : ''}>Draft (Review first)</option>
                  </select>
                </div>
                <div class="form-field full"><label>Default Invoice Notes</label><input class="input" name="default_invoice_notes" value="${ctx.esc(num.default_invoice_notes || '')}" ${dis} /></div>
                <div class="form-field full"><label>Default Invoice Terms &amp; Conditions</label><textarea class="textarea" rows="2" name="default_invoice_terms" ${dis}>${ctx.esc(num.default_invoice_terms || '')}</textarea></div>
                <div class="form-field full"><label>Default PoS Receipt Footer Message</label><textarea class="textarea" rows="2" name="default_receipt_footer" ${dis}>${ctx.esc(num.default_receipt_footer || '')}</textarea></div>
              </div>
            </div>
          </div>
        </div>

        ${isAdmin ? '<div style="display:flex;justify-content:flex-end;"><button class="btn btn-primary" type="submit">Save Finance, Tax &amp; Numbering Settings</button></div>' : ''}
      </form>
    `;

    if (!isAdmin) return;

    document.getElementById('rs-currency-preset').onchange = (e) => {
      if (!e.target.value) return;
      const [code, sym] = e.target.value.split('|');
      document.getElementById('rs-cur-code').value = code;
      document.getElementById('rs-cur-sym').value = sym;
    };

    const listEl = document.getElementById('rs-tax-rates-list');
    document.getElementById('rs-add-tax-rate').onclick = () => {
      const row = document.createElement('div');
      row.className = 'rs-tax-row';
      row.innerHTML = `<input class="input" data-tr-name placeholder="e.g. Reduced VAT" /><input class="input num" data-tr-rate type="number" step="0.1" min="0" max="100" value="8" style="width:90px;" /><span style="font-size:12px;color:var(--text-muted);">%</span><button type="button" class="btn btn-ghost btn-sm" data-del-tr>✕</button>`;
      row.querySelector('[data-del-tr]').onclick = () => row.remove();
      listEl.appendChild(row);
    };
    listEl.querySelectorAll('[data-del-tr]').forEach((b) => {
      b.onclick = () => b.closest('.rs-tax-row')?.remove();
    });

    document.getElementById('rs-finance-form').onsubmit = async (e) => {
      e.preventDefault();
      const fd = new FormData(e.target);
      const collectedRates = Array.from(listEl.querySelectorAll('.rs-tax-row'))
        .map((row) => ({
          name: row.querySelector('[data-tr-name]').value.trim(),
          rate: parseFloat(row.querySelector('[data-tr-rate]').value || '0') || 0,
          is_default: false,
        }))
        .filter((r) => r.name);

      try {
        ctx.state.settings = await ctx.api('/settings', {
          method: 'PUT',
          body: JSON.stringify({
            ...buildBaseSettingsPayload(ctx.state.settings),
            currency_code: fd.get('currency_code'),
            currency_symbol: fd.get('currency_symbol'),
            default_tax_rate: parseFloat(fd.get('default_tax_rate') || '0') || 0,
            invoice_prefix: fd.get('invoice_prefix'),
            payment_terms_days: parseInt(fd.get('payment_terms_days') || '30', 10) || 30,
            fiscal_year_start_month: parseInt(fd.get('fiscal_year_start_month') || '1', 10) || 1,
            preferences: {
              localization: {
                currency_position: fd.get('currency_position'),
                decimal_places: parseInt(fd.get('decimal_places') || '2', 10),
                number_format: fd.get('number_format'),
                negative_format: fd.get('negative_format'),
                date_format: fd.get('date_format'),
                time_format: fd.get('time_format'),
                week_start: fd.get('week_start'),
                timezone: fd.get('timezone'),
                default_period: fd.get('default_period'),
              },
              tax: {
                tax_label: fd.get('tax_label'),
                tax_mode: fd.get('tax_mode'),
                show_tax_breakdown: e.target.querySelector('[name="show_tax_breakdown"]').checked,
                tax_rates: collectedRates,
              },
              numbering: {
                receipt_prefix: fd.get('receipt_prefix'),
                quotation_prefix: fd.get('quotation_prefix'),
                waybill_prefix: fd.get('waybill_prefix'),
                default_invoice_status: fd.get('default_invoice_status'),
                default_invoice_notes: fd.get('default_invoice_notes'),
                default_invoice_terms: fd.get('default_invoice_terms'),
                default_receipt_footer: fd.get('default_receipt_footer'),
              },
            },
          }),
        });
        ctx.toast('Finance, localization & tax settings saved!', 'success');
        ctx.render();
      } catch (err) { ctx.toast(err.message, 'error'); }
    };
  }

  // ── TAB 4: OPERATIONS, POS & INVENTORY BEHAVIOR ──

  function renderOperationsTab(body, s, prefs, isAdmin, ctx) {
    const ops = prefs.operations || {};
    const dis = isAdmin ? '' : 'disabled';

    body.innerHTML = `
      <form id="rs-ops-form" style="display:flex;flex-direction:column;gap:18px;">
        <div class="grid-2">
          <div class="card">
            <div class="card-header"><div><h3 class="card-title">PoS &amp; Till Checkout Behavior</h3><p class="card-subtitle">Customize retail, restaurant &amp; counter checkout flow</p></div></div>
            <div class="card-body" style="display:flex;flex-direction:column;gap:12px;">
              <div class="form-grid">
                <div class="form-field">
                  <label>Default Payment Account</label>
                  <select class="select" name="default_payment_account" ${dis}>
                    <option value="Cash" ${(ops.default_payment_account || 'Cash') === 'Cash' ? 'selected' : ''}>Cash Drawer</option>
                    <option value="Mpesa" ${ops.default_payment_account === 'Mpesa' ? 'selected' : ''}>M-Pesa Till</option>
                    <option value="Bank" ${ops.default_payment_account === 'Bank' ? 'selected' : ''}>Bank Account</option>
                  </select>
                </div>
                <div class="form-field">
                  <label>Default Walk-in Customer Label</label>
                  <input class="input" name="pos_walkin_label" value="${ctx.esc(ops.pos_walkin_label || 'Walk-in Customer')}" ${dis} />
                </div>
              </div>
              <label class="rs-toggle-row"><input type="checkbox" name="auto_open_receipt" ${ops.auto_open_receipt !== false ? 'checked' : ''} ${dis} /> <div><strong>Auto-Open Printable Receipt After Sale</strong><span>Show customer receipt preview immediately on checkout</span></div></label>
              <label class="rs-toggle-row"><input type="checkbox" name="pos_auto_print" ${ops.pos_auto_print ? 'checked' : ''} ${dis} /> <div><strong>Auto-Trigger Thermal Print Dialog</strong><span>Immediately open browser print dialog when receipt opens</span></div></label>
              <label class="rs-toggle-row"><input type="checkbox" name="pos_allow_negative_stock" ${ops.pos_allow_negative_stock ? 'checked' : ''} ${dis} /> <div><strong>Allow Backorder / Negative Stock Sales</strong><span>Permit selling items even when stock count reaches zero</span></div></label>
            </div>
          </div>

          <div class="card">
            <div class="card-header"><div><h3 class="card-title">Inventory, Alerts &amp; Automation</h3><p class="card-subtitle">Default stock thresholds, live sync &amp; safety prompts</p></div></div>
            <div class="card-body" style="display:flex;flex-direction:column;gap:12px;">
              <div class="form-grid">
                <div class="form-field"><label>Default Low-Stock Reorder Level</label><input class="input num" type="number" min="0" name="default_low_stock_threshold" value="${ops.default_low_stock_threshold ?? 5}" ${dis} /></div>
                <div class="form-field"><label>Default Unit of Measure</label><input class="input" name="default_uom" value="${ctx.esc(ops.default_uom || 'pcs')}" placeholder="pcs / kg / box / hrs" ${dis} /></div>
                <div class="form-field"><label>Overdue Warning Window (days)</label><input class="input num" type="number" min="1" max="90" name="overdue_warning_days" value="${ops.overdue_warning_days ?? 7}" ${dis} /></div>
                <div class="form-field"><label>Low Cash Alert Threshold (${ctx.esc(s.currency_symbol || '$')})</label><input class="input num" type="number" step="0.01" min="0" name="low_cash_warning" value="${((ops.low_cash_warning_cents || 0) / 100).toFixed(2)}" ${dis} /></div>
              </div>
              <label class="rs-toggle-row"><input type="checkbox" name="live_sync_enabled" ${ops.live_sync_enabled !== false ? 'checked' : ''} ${dis} /> <div><strong>Real-Time Database Live Sync (SSE)</strong><span>Auto-refresh dashboards and modules across open tabs</span></div></label>
              <label class="rs-toggle-row"><input type="checkbox" name="keyboard_shortcuts_enabled" ${ops.keyboard_shortcuts_enabled !== false ? 'checked' : ''} ${dis} /> <div><strong>Keyboard Shortcuts (Alt+A App Switcher)</strong><span>Quickly jump between apps from the keyboard</span></div></label>
              <label class="rs-toggle-row"><input type="checkbox" name="confirm_before_delete" ${ops.confirm_before_delete !== false ? 'checked' : ''} ${dis} /> <div><strong>Confirm Before Destructive Actions</strong><span>Prompt for confirmation when deleting records</span></div></label>
            </div>
          </div>
        </div>

        ${isAdmin ? '<div style="display:flex;justify-content:flex-end;"><button class="btn btn-primary" type="submit">Save Operations &amp; PoS Preferences</button></div>' : ''}
      </form>
    `;

    if (!isAdmin) return;
    document.getElementById('rs-ops-form').onsubmit = async (e) => {
      e.preventDefault();
      const f = e.target;
      const fd = new FormData(f);
      const operations = {
        default_payment_account: String(fd.get('default_payment_account') || 'Cash'),
        pos_walkin_label: String(fd.get('pos_walkin_label') || 'Walk-in Customer'),
        auto_open_receipt: f.querySelector('[name="auto_open_receipt"]').checked,
        pos_auto_print: f.querySelector('[name="pos_auto_print"]').checked,
        pos_allow_negative_stock: f.querySelector('[name="pos_allow_negative_stock"]').checked,
        default_low_stock_threshold: parseInt(fd.get('default_low_stock_threshold') || '5', 10) || 5,
        default_uom: String(fd.get('default_uom') || 'pcs'),
        overdue_warning_days: parseInt(fd.get('overdue_warning_days') || '7', 10) || 7,
        low_cash_warning_cents: ctx.parseMoneyToCents(fd.get('low_cash_warning')),
        live_sync_enabled: f.querySelector('[name="live_sync_enabled"]').checked,
        keyboard_shortcuts_enabled: f.querySelector('[name="keyboard_shortcuts_enabled"]').checked,
        confirm_before_delete: f.querySelector('[name="confirm_before_delete"]').checked,
      };
      try {
        ctx.state.settings = await ctx.api('/settings/preferences', {
          method: 'PUT',
          body: JSON.stringify({ operations }),
        });
        ctx.toast('Operations & PoS preferences saved!', 'success');
        ctx.render();
      } catch (err) { ctx.toast(err.message, 'error'); }
    };
  }

  // ── TAB 5: DOCUMENT GENERATION & LAYOUT STUDIO LAUNCHER ──

  function renderDocumentsTab(body, s, prefs, isAdmin, ctx, root) {
    const ds = window.BizzyDocStudio;
    const saved = ctx.state.documentTemplates || [];
    const docTypes = ds ? ds.DOC_TYPES : [];

    body.innerHTML = `
      <div class="card" style="background:var(--brand-gradient);color:#fff;border:none;">
        <div class="card-body" style="display:flex;align-items:center;justify-content:space-between;gap:16px;flex-wrap:wrap;">
          <div>
            <div style="font-size:11px;font-weight:800;letter-spacing:0.08em;text-transform:uppercase;opacity:0.85;">Visual Document Studio</div>
            <h3 style="margin:4px 0;font-size:20px;font-weight:800;">Drag, Move, Resize &amp; Print at Any Paper Size</h3>
            <p style="margin:0;font-size:13px;opacity:0.9;max-width:640px;">Set a completely different template &amp; page size for each document — e.g. an <strong>A4 Executive Invoice PDF</strong>, an <strong>80mm Thermal PoS Receipt</strong>, a <strong>100×150mm Shipping Label</strong>, and a <strong>180×80mm Event Ticket</strong>.</p>
          </div>
          <button type="button" class="btn" id="rs-open-studio-hero" style="background:#fff;color:#0f172a;font-weight:800;">🎨 Open Document Studio →</button>
        </div>
      </div>

      <div class="rs-doc-cards-grid">
        ${docTypes.map((dt) => {
          const active = ds.getActiveTemplateForType(dt.id, saved);
          const savedForDt = saved.filter((t) => t.doc_type === dt.id);
          const presetsCount = ds.BUILTIN_PRESETS.filter((p) => p.doc_type === dt.id).length;
          return `
            <div class="card">
              <div class="card-body" style="display:flex;flex-direction:column;gap:10px;">
                <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;">
                  <div>
                    <div style="font-weight:800;font-size:14.5px;">${ctx.esc(dt.label)}</div>
                    <div style="font-size:12px;color:var(--text-muted);">${ctx.esc(dt.desc)}</div>
                  </div>
                  <span class="badge badge-sky">${ctx.esc(active.paper_size)}</span>
                </div>
                <div style="padding:10px 12px;border-radius:var(--radius-sm);background:var(--surface-subtle);border:1px solid var(--border);font-size:12.5px;">
                  <div style="font-weight:700;">Active: ${ctx.esc(active.name)}</div>
                  <div style="color:var(--text-muted);font-size:11.5px;margin-top:2px;">
                    ${active.width_mm} × ${active.height_mm} mm (${ctx.esc(active.orientation)}) · ${presetsCount} presets · ${savedForDt.length} saved
                  </div>
                </div>
                <div style="display:flex;gap:8px;margin-top:auto;">
                  <button type="button" class="btn btn-primary btn-sm" data-edit-doc-type="${dt.id}" style="flex:1;">✎ Design Layout</button>
                </div>
              </div>
            </div>
          `;
        }).join('')}
      </div>

      ${saved.length > 0 ? `
        <div class="card">
          <div class="card-header"><div><h3 class="card-title">Your Saved Custom Templates (${saved.length})</h3><p class="card-subtitle">Activate, edit, duplicate, or remove saved layouts</p></div></div>
          <div class="card-body" style="padding:0;">
            <div class="table-wrap">
              <table>
                <thead><tr><th>Template Name</th><th>Document Type</th><th>Paper Size</th><th>Status</th><th class="text-right">Actions</th></tr></thead>
                <tbody>
                  ${saved.map((t) => `
                    <tr>
                      <td><strong>${ctx.esc(t.name)}</strong></td>
                      <td><span class="badge badge-muted">${ctx.esc(t.doc_type)}</span></td>
                      <td class="num">${ctx.esc(t.paper_size)} (${t.width_mm}×${t.height_mm}mm)</td>
                      <td>${t.is_default ? '<span class="badge badge-emerald">★ Active Default</span>' : '<span class="badge badge-muted">Saved</span>'}</td>
                      <td class="text-right" style="white-space:nowrap;">
                        ${isAdmin && !t.is_default ? `<button type="button" class="btn btn-secondary btn-sm" data-act-tpl="${ctx.esc(t.id)}">Set Active</button>` : ''}
                        <button type="button" class="btn btn-ghost btn-sm" data-open-tpl="${ctx.esc(t.doc_type)}">Edit</button>
                        ${isAdmin ? `<button type="button" class="btn btn-ghost btn-sm" data-dup-tpl="${ctx.esc(t.id)}">Duplicate</button>` : ''}
                        ${isAdmin ? `<button type="button" class="btn btn-danger btn-sm" data-del-tpl="${ctx.esc(t.id)}">Delete</button>` : ''}
                      </td>
                    </tr>
                  `).join('')}
                </tbody>
              </table>
            </div>
          </div>
        </div>
      ` : ''}
    `;

    document.getElementById('rs-open-studio-hero').onclick = () => ctx.navigate('doc_studio');
    body.querySelectorAll('[data-edit-doc-type]').forEach((b) => {
      b.onclick = () => {
        window.BizzyDocStudio?.openForDocType(b.dataset.editDocType);
        ctx.navigate('doc_studio');
      };
    });
    body.querySelectorAll('[data-open-tpl]').forEach((b) => {
      b.onclick = () => {
        window.BizzyDocStudio?.openForDocType(b.dataset.openTpl);
        ctx.navigate('doc_studio');
      };
    });
    body.querySelectorAll('[data-act-tpl]').forEach((b) => {
      b.onclick = async () => {
        try {
          await ctx.api(`/documents/templates/${b.dataset.actTpl}/activate`, { method: 'POST' });
          ctx.state.documentTemplates = await window.BizzyDocStudio.ensureTemplatesLoaded(ctx);
          ctx.toast('Active template updated!', 'success');
          render(root, ctx);
        } catch (err) { ctx.toast(err.message, 'error'); }
      };
    });
    body.querySelectorAll('[data-dup-tpl]').forEach((b) => {
      b.onclick = async () => {
        try {
          await ctx.api(`/documents/templates/${b.dataset.dupTpl}/duplicate`, { method: 'POST' });
          ctx.state.documentTemplates = await window.BizzyDocStudio.ensureTemplatesLoaded(ctx);
          ctx.toast('Template duplicated!', 'success');
          render(root, ctx);
        } catch (err) { ctx.toast(err.message, 'error'); }
      };
    });
    body.querySelectorAll('[data-del-tpl]').forEach((b) => {
      b.onclick = async () => {
        if (!confirm('Delete this saved template permanently?')) return;
        try {
          await ctx.api(`/documents/templates/${b.dataset.delTpl}`, { method: 'DELETE' });
          ctx.state.documentTemplates = await window.BizzyDocStudio.ensureTemplatesLoaded(ctx);
          ctx.toast('Template deleted.');
          render(root, ctx);
        } catch (err) { ctx.toast(err.message, 'error'); }
      };
    });
  }

  // ── TAB 6: INDUSTRY MODULES ──

  function renderModulesTab(body, s, isAdmin, ctx) {
    const allMods = window.BizzyModules?.CATALOG || [];
    const enabledSet = new Set(s.enabled_modules || []);
    const q = uiState.moduleQuery.trim().toLowerCase();
    const filtered = allMods.filter((m) => !q || m.name.toLowerCase().includes(q) || m.tagline.toLowerCase().includes(q));

    body.innerHTML = `
      <div class="card">
        <div class="card-header">
          <div>
            <h3 class="card-title">Active Industry &amp; Business Modules</h3>
            <p class="card-subtitle">Combine any apps under one unified ledger — only installed apps appear in your sidebar</p>
          </div>
          <span class="badge badge-sky">${enabledSet.size} of ${allMods.length} active</span>
        </div>
        <div class="card-body">
          <form id="modules-settings-form" style="display:flex;flex-direction:column;gap:14px;">
            <div style="display:flex;gap:12px;flex-wrap:wrap;align-items:flex-end;">
              <div class="form-field" style="flex:1;min-width:220px;max-width:340px;">
                <label>Primary Module</label>
                <select class="select" name="primary_module" id="set-primary-mod" ${isAdmin ? '' : 'disabled'}>
                  ${allMods.map((m) => `<option value="${ctx.esc(m.id)}" ${s.primary_module === m.id ? 'selected' : ''}>${ctx.esc(m.name)}</option>`).join('')}
                </select>
              </div>
              <div class="form-field" style="flex:1;min-width:200px;">
                <label>Filter Modules</label>
                <input type="search" class="input" id="rs-mod-filter" placeholder="Search 18 modules..." value="${ctx.esc(uiState.moduleQuery)}" />
              </div>
            </div>
            <div class="module-grid">
              ${filtered.map((m) => `
                <label class="module-option ${enabledSet.has(m.id) ? 'selected' : ''}">
                  <input type="checkbox" name="enabled_mod" value="${ctx.esc(m.id)}" ${enabledSet.has(m.id) ? 'checked' : ''} ${isAdmin ? '' : 'disabled'} />
                  <div>
                    <div style="font-weight:700;font-size:13px;">${ctx.esc(m.name)} ${s.primary_module === m.id ? '<span class="badge badge-primary" style="margin-left:4px;">Primary</span>' : ''}</div>
                    <div style="font-size:12px;color:var(--text-muted);">${ctx.esc(m.tagline)}</div>
                  </div>
                </label>
              `).join('')}
            </div>
            ${isAdmin ? '<div style="display:flex;justify-content:flex-end;"><button class="btn btn-primary" type="submit">Save Industry Modules</button></div>' : ''}
          </form>
        </div>
      </div>
    `;

    const filterInput = document.getElementById('rs-mod-filter');
    filterInput.oninput = (e) => {
      uiState.moduleQuery = e.target.value;
      renderModulesTab(body, s, isAdmin, ctx);
      const next = document.getElementById('rs-mod-filter');
      if (next) { next.focus(); next.setSelectionRange(uiState.moduleQuery.length, uiState.moduleQuery.length); }
    };

    if (!isAdmin) return;
    const primSel = document.getElementById('set-primary-mod');
    primSel.onchange = () => {
      const cb = body.querySelector(`input[name="enabled_mod"][value="${primSel.value}"]`);
      if (cb) cb.checked = true;
    };
    document.getElementById('modules-settings-form').onsubmit = async (e) => {
      e.preventDefault();
      const fd = new FormData(e.target);
      const primary_module = String(fd.get('primary_module') || 'retail');
      const checkedVisible = new Set(fd.getAll('enabled_mod').map(String));
      // Preserve enabled modules hidden by filter
      const visibleIds = new Set(filtered.map((m) => m.id));
      const preserved = (s.enabled_modules || []).filter((id) => !visibleIds.has(id));
      const enabled_modules = Array.from(new Set([primary_module, ...preserved, ...checkedVisible]));
      try {
        ctx.state.settings = await ctx.api('/settings/modules', {
          method: 'PUT',
          body: JSON.stringify({ primary_module, enabled_modules, seed_missing_demo: false }),
        });
        ctx.state.dashboard = null;
        ctx.toast(`Industry modules updated (${ctx.state.settings.enabled_modules.length} active)!`, 'success');
        ctx.render();
      } catch (err) { ctx.toast(err.message, 'error'); }
    };
  }

  // ── TAB 7: TEAM MEMBERS, ROLES & SECURITY ──

  function renderTeamTab(body, s, isAdmin, ctx) {
    body.innerHTML = `
      <div class="grid-2">
        <div class="card">
          <div class="card-header">
            <div><h3 class="card-title">Team Members (${(ctx.state.users || []).length})</h3><p class="card-subtitle">Manage user accounts, roles, active status &amp; resets</p></div>
            ${isAdmin ? '<button class="btn btn-primary btn-sm" id="add-user-btn">+ Add User</button>' : ''}
          </div>
          <div class="card-body">
            <div class="stack-list">
              ${(ctx.state.users || []).map((u) => `
                <div class="list-item">
                  <div class="list-item-main">
                    <div class="list-item-title">${ctx.esc(u.full_name)} <span class="badge badge-primary">${ctx.esc(u.role)}</span> ${u.active ? '' : '<span class="badge badge-rose">Inactive</span>'}</div>
                    <div class="list-item-sub">${ctx.esc(u.email)}</div>
                  </div>
                  <div style="display:flex;gap:6px;align-items:center;">
                    ${isAdmin ? `<button type="button" class="btn btn-secondary btn-sm" data-edit-user="${ctx.esc(u.id)}">Edit</button>` : ''}
                    ${isAdmin && u.id !== ctx.state.user.id
                      ? `<button type="button" class="btn btn-danger btn-sm" data-del-user="${ctx.esc(u.id)}">Remove</button>`
                      : '<span style="font-size:11.5px;color:var(--text-soft);">You</span>'}
                  </div>
                </div>
              `).join('')}
            </div>
          </div>
        </div>

        <div style="display:flex;flex-direction:column;gap:16px;">
          <div class="card">
            <div class="card-header"><div><h3 class="card-title">Change Your Password</h3><p class="card-subtitle">Update your personal Argon2id-protected password</p></div></div>
            <div class="card-body">
              <form id="pw-form" class="form-grid">
                <div class="form-field full"><label>Current Password</label><input class="input" type="password" name="current_password" required /></div>
                <div class="form-field full"><label>New Password (min 8 chars)</label><input class="input" type="password" name="new_password" required minlength="8" /></div>
                <div class="form-field full"><button class="btn btn-secondary" type="submit">Update Password</button></div>
              </form>
            </div>
          </div>

          <div class="card">
            <div class="card-header"><div><h3 class="card-title">Role Permissions Reference</h3><p class="card-subtitle">Built-in workspace access levels</p></div></div>
            <div class="card-body" style="font-size:12.5px;display:flex;flex-direction:column;gap:8px;">
              <div><span class="badge badge-primary">admin</span> Full access to Settings, Document Studio saves, Modules, Users &amp; Data Backups.</div>
              <div><span class="badge badge-sky">manager</span> Full daily operations across enabled modules, invoices, ledger &amp; reports.</div>
              <div><span class="badge badge-muted">member</span> Standard operational access for PoS, tasks, CRM &amp; document printing.</div>
            </div>
          </div>
        </div>
      </div>
    `;

    document.getElementById('pw-form').onsubmit = async (e) => {
      e.preventDefault();
      const fd = new FormData(e.target);
      try {
        await ctx.api('/settings/password', { method: 'POST', body: JSON.stringify(Object.fromEntries(fd.entries())) });
        ctx.toast('Password updated successfully.', 'success');
        e.target.reset();
      } catch (err) { ctx.toast(err.message, 'error'); }
    };

    if (!isAdmin) return;

    document.getElementById('add-user-btn').onclick = () => {
      ctx.openModal({
        title: 'Add Team Member',
        bodyHtml: `
          <form id="user-form" class="form-grid">
            <div class="form-field full"><label>Full Name</label><input class="input" name="full_name" required /></div>
            <div class="form-field full"><label>Email</label><input class="input" type="email" name="email" required /></div>
            <div class="form-field"><label>Role</label><select class="select" name="role"><option value="member">Member</option><option value="manager">Manager</option><option value="admin">Admin</option></select></div>
            <div class="form-field"><label>Initial Password (min 8 chars)</label><input class="input" type="password" name="password" required minlength="8" /></div>
          </form>
        `,
        footerHtml: `<button class="btn btn-secondary" type="button" id="u-cancel">Cancel</button><button class="btn btn-primary" type="submit" form="user-form">Create User</button>`,
        onMount: () => {
          document.getElementById('u-cancel').onclick = ctx.closeModal;
          document.getElementById('user-form').onsubmit = async (e) => {
            e.preventDefault();
            try {
              await ctx.api('/settings/users', { method: 'POST', body: JSON.stringify(Object.fromEntries(new FormData(e.target).entries())) });
              ctx.toast('Team member created.', 'success');
              ctx.closeModal();
              await ctx.refreshCurrentRoute();
            } catch (err) { ctx.toast(err.message, 'error'); }
          };
        },
      });
    };

    body.querySelectorAll('[data-edit-user]').forEach((b) => {
      b.onclick = () => {
        const u = (ctx.state.users || []).find((x) => x.id === b.dataset.editUser);
        if (!u) return;
        const isSelf = u.id === ctx.state.user.id;
        ctx.openModal({
          title: `Edit User · ${u.full_name}`,
          bodyHtml: `
            <form id="edit-user-form" class="form-grid">
              <div class="form-field full"><label>Full Name</label><input class="input" name="full_name" required value="${ctx.esc(u.full_name)}" /></div>
              <div class="form-field"><label>Role</label>
                <select class="select" name="role" ${isSelf ? 'disabled' : ''}>
                  <option value="member" ${u.role === 'member' ? 'selected' : ''}>Member</option>
                  <option value="manager" ${u.role === 'manager' ? 'selected' : ''}>Manager</option>
                  <option value="admin" ${u.role === 'admin' ? 'selected' : ''}>Admin</option>
                </select>
              </div>
              <div class="form-field"><label>Account Status</label>
                <select class="select" name="active" ${isSelf ? 'disabled' : ''}>
                  <option value="1" ${u.active ? 'selected' : ''}>Active</option>
                  <option value="0" ${!u.active ? 'selected' : ''}>Suspended / Inactive</option>
                </select>
              </div>
              <div class="form-field full"><label>Reset Password (optional, leave blank to keep current)</label><input class="input" type="password" name="password" minlength="8" placeholder="New password..." /></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="eu-cancel">Cancel</button><button class="btn btn-primary" type="submit" form="edit-user-form">Save User</button>`,
          onMount: () => {
            document.getElementById('eu-cancel').onclick = ctx.closeModal;
            document.getElementById('edit-user-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api(`/settings/users/${u.id}`, {
                  method: 'PUT',
                  body: JSON.stringify({
                    full_name: fd.get('full_name'),
                    role: isSelf ? u.role : fd.get('role'),
                    active: isSelf ? true : fd.get('active') === '1',
                    password: fd.get('password') || null,
                  }),
                });
                ctx.toast('User updated!', 'success');
                ctx.closeModal();
                await ctx.refreshCurrentRoute();
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      };
    });

    body.querySelectorAll('[data-del-user]').forEach((b) => {
      b.onclick = async () => {
        if (!confirm('Remove this user account?')) return;
        try {
          await ctx.api(`/settings/users/${b.dataset.delUser}`, { method: 'DELETE' });
          ctx.toast('User removed.');
          await ctx.refreshCurrentRoute();
        } catch (err) { ctx.toast(err.message, 'error'); }
      };
    });
  }

  // ── TAB 8: DATA BACKUP, TEMPLATE BUNDLE IMPORT/EXPORT & RESET ──

  function renderDataTab(body, s, prefs, isAdmin, ctx, root) {
    body.innerHTML = `
      <div class="grid-2">
        <div class="card">
          <div class="card-header"><div><h3 class="card-title">Full Data Backups</h3><p class="card-subtitle">Own 100% of your workspace data — export anytime</p></div></div>
          <div class="card-body" style="display:flex;flex-direction:column;gap:10px;">
            <a class="btn btn-primary" href="/api/settings/export.json">⬇ Export Full Workspace JSON Backup</a>
            <a class="btn btn-secondary" href="/api/transactions/export.csv">⬇ Export Financial Ledger CSV</a>
            <div class="rs-hint">Full JSON backup includes settings, rich preferences, custom document templates, contacts, products, invoices, transactions &amp; tasks.</div>
          </div>
        </div>

        <div class="card">
          <div class="card-header"><div><h3 class="card-title">Customization &amp; Template Portability</h3><p class="card-subtitle">Share themes, settings &amp; custom document templates between Bizzy instances</p></div></div>
          <div class="card-body" style="display:flex;flex-direction:column;gap:10px;">
            <button type="button" class="btn btn-secondary" id="rs-export-bundle">📦 Export Preferences &amp; Templates Bundle (.json)</button>
            ${isAdmin ? `
              <button type="button" class="btn btn-secondary" id="rs-import-bundle-btn">⬆ Import Preferences &amp; Templates Bundle</button>
              <input type="file" id="rs-import-bundle-file" accept="application/json" style="display:none;" />
            ` : ''}
          </div>
        </div>
      </div>

      ${isAdmin ? `
        <div class="card">
          <div class="card-header"><div><h3 class="card-title">Workspace Maintenance &amp; Reset</h3><p class="card-subtitle">Reset customization preferences without touching financial records</p></div></div>
          <div class="card-body" style="display:flex;gap:10px;flex-wrap:wrap;">
            <button type="button" class="btn btn-secondary" id="rs-seed-demo">✨ Load Sample Demo Data (Empty Workspace)</button>
            <button type="button" class="btn btn-danger" id="rs-reset-prefs">↺ Reset Preferences &amp; Theme to Defaults</button>
          </div>
        </div>
      ` : ''}
    `;

    document.getElementById('rs-export-bundle').onclick = async () => {
      const templates = await (window.BizzyDocStudio?.ensureTemplatesLoaded(ctx) || Promise.resolve([]));
      const bundle = {
        exported_at: new Date().toISOString(),
        kind: 'bizzy_customization_bundle',
        preferences: ctx.state.settings.preferences || {},
        document_templates: templates.map((t) => ({
          doc_type: t.doc_type,
          name: t.name,
          description: t.description,
          preset_key: t.preset_key,
          paper_size: t.paper_size,
          width_mm: t.width_mm,
          height_mm: t.height_mm,
          orientation: t.orientation,
          is_default: t.is_default,
          layout: t.layout,
        })),
      };
      const blob = new Blob([JSON.stringify(bundle, null, 2)], { type: 'application/json' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = 'bizzy-customization-bundle.json';
      a.click();
      setTimeout(() => URL.revokeObjectURL(url), 1000);
    };

    if (!isAdmin) return;

    const impInput = document.getElementById('rs-import-bundle-file');
    document.getElementById('rs-import-bundle-btn').onclick = () => impInput.click();
    impInput.onchange = async (e) => {
      const f = e.target.files?.[0];
      if (!f) return;
      try {
        const text = await f.text();
        const parsed = JSON.parse(text);
        const res = await ctx.api('/settings/import-bundle', {
          method: 'POST',
          body: JSON.stringify({
            preferences: parsed.preferences || parsed.settings?.preferences || null,
            document_templates: parsed.document_templates || [],
          }),
        });
        ctx.state.settings = res.settings;
        applyWorkspacePreferences(ctx.state.settings);
        if (window.BizzyDocStudio) await window.BizzyDocStudio.ensureTemplatesLoaded(ctx);
        ctx.toast(`Imported customization bundle (${res.imported_templates} templates)!`, 'success');
        ctx.render();
      } catch (err) { ctx.toast(err.message, 'error'); }
    };

    document.getElementById('rs-seed-demo').onclick = async () => {
      try {
        await ctx.api('/settings/seed-demo', { method: 'POST' });
        ctx.toast('Demo dataset loaded!', 'success');
        await ctx.refreshCurrentRoute();
      } catch (err) { ctx.toast(err.message, 'error'); }
    };

    document.getElementById('rs-reset-prefs').onclick = async () => {
      if (!confirm('Reset appearance, formatting, tax, and operations preferences back to Bizzy defaults? (Your business records & templates are kept.)')) return;
      try {
        localStorage.removeItem('bizzy_theme');
        ctx.state.settings = await ctx.api('/settings/preferences/reset', { method: 'POST' });
        applyWorkspacePreferences(ctx.state.settings);
        ctx.toast('Preferences reset to factory defaults.', 'success');
        ctx.render();
      } catch (err) { ctx.toast(err.message, 'error'); }
    };
  }

  function buildBaseSettingsPayload(s) {
    return {
      company_name: s.company_name || 'Bizzy Business',
      tagline: s.tagline || '',
      email: s.email || '',
      phone: s.phone || '',
      address: s.address || '',
      tax_id: s.tax_id || '',
      currency_code: s.currency_code || 'USD',
      currency_symbol: s.currency_symbol || '$',
      default_tax_rate: s.default_tax_rate ?? 0,
      invoice_prefix: s.invoice_prefix || 'INV',
      payment_terms_days: s.payment_terms_days ?? 30,
      fiscal_year_start_month: s.fiscal_year_start_month ?? 1,
    };
  }

  window.BizzySettingsUI = {
    ACCENT_PRESETS,
    render,
    setActiveTab: (tabId) => {
      if (SETTINGS_TABS.some((t) => t.id === tabId)) {
        uiState.activeTab = tabId;
      }
    },
    applyWorkspacePreferences,
    formatMoneyWithSettings,
    formatDateWithSettings,
  };
})();
