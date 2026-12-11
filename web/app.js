(() => {
  'use strict';

  const state = {
    needsSetup: false,
    authenticated: false,
    user: null,
    settings: {
      company_name: '',
      logo_data_url: '',
      currency_code: '',
      currency_symbol: '',
      default_tax_rate: 0,
      invoice_prefix: 'INV',
      payment_terms_days: 30,
      primary_module: '',
      enabled_modules: [],
      preferences: {},
    },
    documentTemplates: [],
    paymentProviders: [],
    route: 'apps',
    period: 'last_6_months',
    moduleFilter: 'all',
    switcherQuery: '',
    liveConnected: false,
    lastSyncTs: null,
    categories: { income: [], expense: [] },
    setupWizard: {
      step: 1,
      company_name: '',
      logo_data_url: '',
      currency_preset: 'KES|Ksh ',
      default_tax_rate: '0',
      full_name: '',
      email: '',
      password: '',
      selectedModules: [],
      primaryModule: '',
    },
    dashboard: null,
    invoices: [],
    transactions: [],
    contacts: [],
    products: [],
    tasks: [],
    users: [],
    filters: {
      invoiceStatus: 'all',
      invoiceQ: '',
      txKind: 'all',
      txAccount: 'all',
      txQ: '',
      contactKind: 'all',
      contactQ: '',
      productKind: 'all',
      productLowOnly: false,
      productQ: '',
    },
    sidebarOpen: false,
  };

  let eventSource = null;
  let sseRefreshTimer = null;
  let pendingLiveRefresh = false;

  const CHART_COLORS = [
    '#1d4ed8',
    '#06b6d4',
    '#0ea5e9',
    '#14b8a6',
    '#2563eb',
    '#22d3ee',
    '#10b981',
    '#f59e0b',
  ];

  const ICONS = {
    dashboard: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="7" height="9" rx="1.5"/><rect x="14" y="3" width="7" height="5" rx="1.5"/><rect x="14" y="12" width="7" height="9" rx="1.5"/><rect x="3" y="16" width="7" height="5" rx="1.5"/></svg>',
    reports: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M3 3v18h18"/><path d="M7 14l4-4 3 3 6-6"/></svg>',
    simulator: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="9"/><polygon points="16.24 7.76 14.12 14.12 7.76 16.24 9.88 9.88 16.24 7.76"/></svg>',
    invoices: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><path d="M14 2v6h6"/><path d="M8 13h8M8 17h5"/></svg>',
    transactions: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 2v20M17 5H9.5a3.5 3.5 0 0 0 0 7h5a3.5 3.5 0 0 1 0 7H6"/></svg>',
    contacts: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M17 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M23 21v-2a4 4 0 0 0-3-3.87"/><path d="M16 3.13a4 4 0 0 1 0 7.75"/></svg>',
    products: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16z"/><path d="M3.27 6.96L12 12.01l8.73-5.05M12 22.08V12"/></svg>',
    tasks: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M9 11l3 3L22 4"/><path d="M21 12v7a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11"/></svg>',
    settings: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.604.852.997 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>',
    plus: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2"><path d="M12 5v14M5 12h14"/></svg>',
    menu: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M3 12h18M3 6h18M3 18h18"/></svg>',
    sun: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="5"/><path d="M12 1v2M12 21v2M4.22 4.22l1.42 1.42M18.36 18.36l1.42 1.42M1 12h2M21 12h2M4.22 19.78l1.42-1.42M18.36 5.64l1.42-1.42"/></svg>',
    moon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg>',
    logout: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/><polyline points="16 17 21 12 16 7"/><line x1="21" y1="12" x2="9" y2="12"/></svg>',
    download: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg>',
    printer: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="6 9 6 2 18 2 18 9"/><path d="M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2"/><rect x="6" y="14" width="12" height="8"/></svg>',
    trendUp: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="23 6 13.5 15.5 8.5 10.5 1 18"/><polyline points="17 6 23 6 23 12"/></svg>',
    trendDown: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="23 18 13.5 8.5 8.5 13.5 1 6"/><polyline points="17 18 23 18 23 12"/></svg>',
    wallet: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="2" y="5" width="20" height="14" rx="2"/><path d="M16 12h.01"/></svg>',
    clock: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/></svg>',
    waffle: '<svg viewBox="0 0 24 24" fill="currentColor"><rect x="3" y="3" width="4.5" height="4.5" rx="1"/><rect x="9.75" y="3" width="4.5" height="4.5" rx="1"/><rect x="16.5" y="3" width="4.5" height="4.5" rx="1"/><rect x="3" y="9.75" width="4.5" height="4.5" rx="1"/><rect x="9.75" y="9.75" width="4.5" height="4.5" rx="1"/><rect x="16.5" y="9.75" width="4.5" height="4.5" rx="1"/><rect x="3" y="16.5" width="4.5" height="4.5" rx="1"/><rect x="9.75" y="16.5" width="4.5" height="4.5" rx="1"/><rect x="16.5" y="16.5" width="4.5" height="4.5" rx="1"/></svg>',
    apps: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><path d="M17.5 14v7M14 17.5h7"/></svg>',
    docStudio: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="18" height="18" rx="2"/><path d="M3 9h18M9 21V9"/><path d="M13 13h5M13 17h3"/></svg>',
    search: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="11" cy="11" r="7"/><line x1="21" y1="21" x2="16.65" y2="16.65"/></svg>',
  };

  // --- Utilities ---

  function esc(val) {
    return String(val ?? '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');
  }

  function todayIso() {
    return new Date().toISOString().slice(0, 10);
  }

  function addDaysIso(days) {
    const d = new Date();
    d.setDate(d.getDate() + Number(days || 0));
    return d.toISOString().slice(0, 10);
  }

  function formatMoney(cents, compact = false) {
    if (window.BizzySettingsUI?.formatMoneyWithSettings) {
      return window.BizzySettingsUI.formatMoneyWithSettings(cents, state.settings, compact);
    }
    const sym = state.settings?.currency_symbol || '$';
    const num = Number(cents || 0) / 100;
    const sign = num < 0 ? '-' : '';
    const abs = Math.abs(num);
    if (compact) {
      if (abs >= 1_000_000) return `${sign}${sym}${(abs / 1_000_000).toFixed(1)}M`;
      if (abs >= 1_000) return `${sign}${sym}${(abs / 1_000).toFixed(1)}k`;
      return `${sign}${sym}${abs.toFixed(0)}`;
    }
    return `${sign}${sym}${abs.toLocaleString(undefined, {
      minimumFractionDigits: 2,
      maximumFractionDigits: 2,
    })}`;
  }

  function formatDate(iso) {
    if (window.BizzySettingsUI?.formatDateWithSettings) {
      return window.BizzySettingsUI.formatDateWithSettings(iso, state.settings);
    }
    return String(iso || '');
  }

  function centsToInput(cents) {
    return (Number(cents || 0) / 100).toFixed(2);
  }

  function parseMoneyToCents(val) {
    const parsed = parseFloat(String(val ?? '0').replace(/[^0-9.-]/g, ''));
    if (!Number.isFinite(parsed)) return 0;
    return Math.round(parsed * 100);
  }

  function initials(name) {
    return String(name || 'U')
      .trim()
      .split(/\s+/)
      .slice(0, 2)
      .map((p) => p[0]?.toUpperCase() || '')
      .join('');
  }

  function businessLogoSrc() {
    const custom = state.settings?.logo_data_url;
    return custom && custom.startsWith('data:image/') ? custom : '/assets/logo.png';
  }

  function hasCustomLogo() {
    const custom = state.settings?.logo_data_url;
    return Boolean(custom && custom.startsWith('data:image/'));
  }

  function readLogoFileToDataUrl(file) {
    return new Promise((resolve, reject) => {
      if (!file) return reject(new Error('No file selected.'));
      const allowed = ['image/png', 'image/jpeg', 'image/webp', 'image/gif'];
      if (!allowed.includes(file.type)) {
        return reject(new Error('Please upload a PNG, JPG, WebP, or GIF image.'));
      }
      if (file.size > 10 * 1024 * 1024) {
        return reject(new Error('Logo file is too large (max 10 MB).'));
      }
      const reader = new FileReader();
      reader.onerror = () => reject(new Error('Failed to read image file.'));
      reader.onload = () => {
        const rawUrl = String(reader.result || '');
        const img = new Image();
        img.onerror = () => reject(new Error('Selected file is not a valid image.'));
        img.onload = () => {
          try {
            const maxDim = 256;
            const scale = Math.min(1, maxDim / Math.max(img.width || 1, img.height || 1));
            const w = Math.max(1, Math.round((img.width || maxDim) * scale));
            const h = Math.max(1, Math.round((img.height || maxDim) * scale));
            const canvas = document.createElement('canvas');
            canvas.width = w;
            canvas.height = h;
            const c = canvas.getContext('2d');
            c.drawImage(img, 0, 0, w, h);
            const out = canvas.toDataURL('image/png');
            resolve(out);
          } catch (_) {
            if (rawUrl.length <= 1_400_000) resolve(rawUrl);
            else reject(new Error('Could not resize image. Please use a smaller logo.'));
          }
        };
        img.src = rawUrl;
      };
      reader.readAsDataURL(file);
    });
  }

  function toast(message, type = 'info') {
    const root = document.getElementById('toast-root');
    const el = document.createElement('div');
    el.className = `toast ${type === 'error' ? 'toast-error' : type === 'success' ? 'toast-success' : ''}`;
    el.textContent = message;
    root.appendChild(el);
    setTimeout(() => {
      el.style.opacity = '0';
      el.style.transition = 'opacity 0.25s ease';
      setTimeout(() => el.remove(), 250);
    }, 3400);
  }

  async function api(path, options = {}) {
    const opts = {
      credentials: 'same-origin',
      headers: { 'Content-Type': 'application/json', ...(options.headers || {}) },
      ...options,
    };
    const res = await fetch(`/api${path}`, opts);
    if (res.status === 401 && !path.startsWith('/auth/')) {
      state.authenticated = false;
      state.user = null;
      disconnectLiveEvents();
      render();
      throw new Error('Session expired. Please sign in again.');
    }
    const contentType = res.headers.get('content-type') || '';
    const data = contentType.includes('application/json') ? await res.json() : await res.text();
    if (!res.ok) {
      const msg = data?.error?.message || `Request failed (${res.status})`;
      throw new Error(msg);
    }
    return data;
  }

  // --- Theme ---

  function initTheme() {
    const saved = localStorage.getItem('bizzy_theme');
    const prefersDark = window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches;
    const theme = saved || (prefersDark ? 'dark' : 'light');
    document.documentElement.setAttribute('data-theme', theme);
  }

  function toggleTheme() {
    const cur = document.documentElement.getAttribute('data-theme') || 'light';
    const next = cur === 'dark' ? 'light' : 'dark';
    document.documentElement.setAttribute('data-theme', next);
    localStorage.setItem('bizzy_theme', next);
    window.BizzySettingsUI?.applyWorkspacePreferences(state.settings);
    render();
  }

  // --- Modal Helper ---

  function openModal({ title, bodyHtml, footerHtml = '', large = false, onMount = null }) {
    const root = document.getElementById('modal-root');
    root.innerHTML = `
      <div class="modal-backdrop" id="active-modal-backdrop">
        <div class="modal ${large ? 'modal-lg' : ''}" role="dialog" aria-modal="true">
          <div class="modal-header">
            <h2>${esc(title)}</h2>
            <button type="button" class="btn btn-ghost btn-icon" id="modal-close-btn" aria-label="Close">✕</button>
          </div>
          <div class="modal-body">${bodyHtml}</div>
          ${footerHtml ? `<div class="modal-footer">${footerHtml}</div>` : ''}
        </div>
      </div>
    `;
    const backdrop = document.getElementById('active-modal-backdrop');
    document.getElementById('modal-close-btn').onclick = closeModal;
    backdrop.addEventListener('click', (e) => {
      if (e.target === backdrop) closeModal();
    });
    if (onMount) onMount(backdrop);
  }

  function closeModal() {
    document.getElementById('modal-root').innerHTML = '';
    if (pendingLiveRefresh && state.authenticated) {
      pendingLiveRefresh = false;
      refreshCurrentRoute({ silent: true });
    }
  }

  // --- Real-Time Database Event Stream (SSE) ---

  function isUserEditing() {
    const modalRoot = document.getElementById('modal-root');
    if (modalRoot && modalRoot.children.length > 0) return true;
    if (state.route === 'simulator' && window.BizzySimulator?.isInteracting()) return true;
    if (state.route === 'doc_studio' && window.BizzyDocStudio?.isInteracting()) return true;
    const el = document.activeElement;
    if (!el) return false;
    const tag = el.tagName;
    if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') {
      // Allow live refreshes when user isn't typing in a non-empty form field
      return true;
    }
    return false;
  }

  function updateLiveBadgesInPlace() {
    document.querySelectorAll('[data-live-pill]').forEach((el) => {
      el.classList.toggle('connected', state.liveConnected);
      const lbl = el.querySelector('[data-live-label]');
      if (lbl) lbl.textContent = state.liveConnected ? 'Live DB' : 'Connecting...';
    });
    const acc = state.dashboard?.money_accounts;
    const swMoney = document.getElementById('sw-money-btn');
    if (swMoney && acc) {
      swMoney.innerHTML = `Total: <strong>${esc(formatMoney(acc.total_cents))}</strong> · Cash ${esc(formatMoney(acc.cash_cents, true))} · M-Pesa ${esc(formatMoney(acc.mpesa_cents, true))}`;
    }
  }

  function connectLiveEvents() {
    if (state.settings?.preferences?.operations?.live_sync_enabled === false) {
      disconnectLiveEvents();
      return;
    }
    if (!state.authenticated || eventSource || typeof EventSource === 'undefined') return;
    const es = new EventSource('/api/events');
    eventSource = es;

    es.addEventListener('connected', (e) => {
      state.liveConnected = true;
      try {
        const d = JSON.parse(e.data);
        state.lastSyncTs = d.ts || new Date().toISOString();
      } catch (_) {}
      updateLiveBadgesInPlace();
    });

    es.addEventListener('db_change', (e) => {
      state.liveConnected = true;
      try {
        const d = JSON.parse(e.data);
        state.lastSyncTs = d.ts || new Date().toISOString();
      } catch (_) {}
      clearTimeout(sseRefreshTimer);
      sseRefreshTimer = setTimeout(async () => {
        if (!state.authenticated) return;
        if (isUserEditing()) {
          pendingLiveRefresh = true;
          try {
            const dashQs = `period=${encodeURIComponent(state.period)}&module=${encodeURIComponent(state.moduleFilter)}`;
            state.dashboard = await api(`/dashboard?${dashQs}`);
            updateLiveBadgesInPlace();
          } catch (_) {}
          return;
        }
        await refreshCurrentRoute({ silent: true });
      }, 180);
    });

    es.onerror = () => {
      state.liveConnected = false;
      updateLiveBadgesInPlace();
    };
  }

  function disconnectLiveEvents() {
    clearTimeout(sseRefreshTimer);
    pendingLiveRefresh = false;
    state.liveConnected = false;
    if (eventSource) {
      eventSource.close();
      eventSource = null;
    }
  }

  // --- Data Loaders ---

  async function boot() {
    initTheme();
    try {
      const status = await api('/auth/status');
      state.needsSetup = status.needs_setup;
      state.authenticated = status.authenticated;
      state.user = status.user;
      if (status.settings) {
        state.settings = status.settings;
        window.BizzySettingsUI?.applyWorkspacePreferences(state.settings);
        const defPeriod = state.settings.preferences?.localization?.default_period;
        if (defPeriod) state.period = defPeriod;
      }

      const hashRoute = window.location.hash.replace(/^#/, '');
      const validCore = ['apps', 'apps_store', 'dashboard', 'reports', 'simulator', 'invoices', 'transactions', 'contacts', 'products', 'tasks', 'doc_studio', 'settings'];
      if (validCore.includes(hashRoute) || hashRoute.startsWith('mod_')) {
        state.route = hashRoute;
      } else {
        const landing = state.settings.preferences?.appearance?.default_landing || 'apps';
        if (landing === 'primary_module' && state.settings.primary_module) {
          state.route = `mod_${state.settings.primary_module}`;
        } else if (validCore.includes(landing)) {
          state.route = landing;
        } else {
          state.route = 'apps';
        }
      }

      if (state.authenticated) {
        connectLiveEvents();
        await refreshCurrentRoute();
      } else {
        disconnectLiveEvents();
        render();
      }
    } catch (err) {
      toast(err.message, 'error');
      render();
    }
  }

  function moduleCtx() {
    return {
      state,
      api,
      esc,
      toast,
      openModal,
      closeModal,
      formatMoney,
      formatDate,
      centsToInput,
      parseMoneyToCents,
      todayIso,
      addDaysIso,
      refreshCurrentRoute,
      navigate,
      render,
      openProductModal,
      openContactModal,
      businessLogoSrc,
      hasCustomLogo,
      readLogoFileToDataUrl,
    };
  }

  async function navigate(route) {
    state.route = route;
    state.sidebarOpen = false;
    window.location.hash = route;
    await refreshCurrentRoute();
  }

  async function refreshCurrentRoute(options = {}) {
    if (!state.authenticated) {
      render();
      return;
    }
    try {
      const dashQs = `period=${encodeURIComponent(state.period)}&module=${encodeURIComponent(state.moduleFilter)}`;
      const [freshSettings, freshDash, freshProviders] = await Promise.all([
        api('/settings'),
        api(`/dashboard?${dashQs}`),
        api('/payments/providers').catch(() => []),
      ]);
      state.settings = freshSettings;
      state.paymentProviders = Array.isArray(freshProviders) ? freshProviders : [];
      window.BizzySettingsUI?.applyWorkspacePreferences(state.settings);
      if (state.settings?.preferences?.operations?.live_sync_enabled === false) {
        disconnectLiveEvents();
      } else if (!eventSource) {
        connectLiveEvents();
      }
      state.dashboard = freshDash;
      state.lastSyncTs = freshDash.generated_at || new Date().toISOString();

      switch (state.route) {
        case 'invoices': {
          const qs = new URLSearchParams();
          if (state.filters.invoiceStatus !== 'all') qs.set('status', state.filters.invoiceStatus);
          if (state.filters.invoiceQ.trim()) qs.set('q', state.filters.invoiceQ.trim());
          const [invoices, contacts, products] = await Promise.all([
            api(`/invoices?${qs.toString()}`),
            api('/contacts'),
            api('/products'),
          ]);
          state.invoices = invoices;
          state.contacts = contacts;
          state.products = products;
          break;
        }
        case 'transactions': {
          const qs = new URLSearchParams();
          if (state.filters.txKind !== 'all') qs.set('kind', state.filters.txKind);
          if (state.filters.txAccount !== 'all') qs.set('account', state.filters.txAccount);
          if (state.filters.txQ.trim()) qs.set('q', state.filters.txQ.trim());
          const [txs, contacts, cats] = await Promise.all([
            api(`/transactions?${qs.toString()}`),
            api('/contacts'),
            api('/transactions/categories'),
          ]);
          state.transactions = txs;
          state.contacts = contacts;
          state.categories = cats;
          break;
        }
        case 'contacts': {
          const qs = new URLSearchParams();
          if (state.filters.contactKind !== 'all') qs.set('kind', state.filters.contactKind);
          if (state.filters.contactQ.trim()) qs.set('q', state.filters.contactQ.trim());
          state.contacts = await api(`/contacts?${qs.toString()}`);
          break;
        }
        case 'products': {
          const qs = new URLSearchParams();
          if (state.filters.productKind !== 'all') qs.set('kind', state.filters.productKind);
          if (state.filters.productLowOnly) qs.set('low_stock_only', 'true');
          if (state.filters.productQ.trim()) qs.set('q', state.filters.productQ.trim());
          state.products = await api(`/products?${qs.toString()}`);
          break;
        }
        case 'tasks': {
          const [tasks, contacts, users] = await Promise.all([
            api('/tasks'),
            api('/contacts'),
            api('/settings/users'),
          ]);
          state.tasks = tasks;
          state.contacts = contacts;
          state.users = users;
          break;
        }
        case 'settings': {
          const [users, templates] = await Promise.all([
            api('/settings/users'),
            api('/documents/templates').catch(() => []),
          ]);
          state.users = users;
          state.documentTemplates = templates;
          window.BizzyDocStudio?.setSavedTemplates(templates);
          break;
        }
        case 'doc_studio': {
          const templates = await api('/documents/templates').catch(() => []);
          state.documentTemplates = templates;
          window.BizzyDocStudio?.setSavedTemplates(templates);
          break;
        }
        case 'simulator': {
          if (window.BizzySimulator && !window.BizzySimulator.isInteracting()) {
            await window.BizzySimulator.refreshSnapshot(moduleCtx());
          }
          break;
        }
      }
    } catch (err) {
      if (!options.silent) toast(err.message, 'error');
    }
    render();
  }

  // --- Auth Screens ---

  function renderAuthScreen() {
    const app = document.getElementById('app');
    if (state.needsSetup) {
      const mods = window.BizzyModules?.CATALOG || [];
      const w = state.setupWizard;

      if (w.step === 1) {
        const previewSrc = w.logo_data_url || '/assets/logo.png';
        const isCustom = Boolean(w.logo_data_url);
        app.innerHTML = `
          <div class="auth-page">
            <div class="auth-card" style="max-width:540px;">
              <div class="auth-brand">
                <img src="${esc(previewSrc)}" alt="Business logo" class="brand-logo ${isCustom ? 'is-custom' : ''}" id="setup-brand-logo" />
                <div>
                  <h1>${esc(w.company_name || 'Bizzy')}</h1>
                  <p>Open-Source Business Management · Cash, M-Pesa &amp; Bank</p>
                </div>
              </div>
              <div class="wizard-steps">
                <div class="wizard-step active"><span class="wizard-step-num">1</span> Business &amp; Account</div>
                <div class="wizard-divider"></div>
                <div class="wizard-step"><span class="wizard-step-num">2</span> Choose Your Modules</div>
              </div>
              <h2 class="auth-title">Create your workspace</h2>
              <p class="auth-subtitle">Start with your business profile, logo, and administrator account. Next, you'll pick only the business modules you want installed.</p>
              <form id="setup-step1-form" class="form-grid">
                <div class="form-field full">
                  <label>Business Logo / Profile Image (optional)</label>
                  <div class="logo-upload-row">
                    <img src="${esc(previewSrc)}" alt="Business logo preview" class="logo-upload-preview ${isCustom ? 'is-custom' : ''}" id="setup-logo-preview" title="Click to upload business logo" />
                    <div style="flex:1;min-width:0;">
                      <div style="display:flex;gap:8px;flex-wrap:wrap;align-items:center;">
                        <button type="button" class="btn btn-secondary btn-sm" id="setup-logo-upload-btn">${isCustom ? 'Change Logo' : 'Upload Logo'}</button>
                        ${isCustom ? '<button type="button" class="btn btn-ghost btn-sm" id="setup-logo-remove-btn">Remove</button>' : ''}
                      </div>
                      <div style="font-size:11.5px;color:var(--text-muted);margin-top:5px;">PNG, JPG, or WebP · Shown on the navbar, invoices &amp; receipts</div>
                    </div>
                    <input type="file" id="setup-logo-input" accept="image/png,image/jpeg,image/webp,image/gif" style="display:none;" />
                  </div>
                </div>
                <div class="form-field full">
                  <label>Company / Business Name</label>
                  <input class="input" name="company_name" required value="${esc(w.company_name)}" placeholder="e.g. Savannah Ventures Ltd" />
                </div>
                <div class="form-field">
                  <label>Currency</label>
                  <select class="select" name="currency_preset">
                    ${[
                      ['KES|Ksh ', 'KES (Ksh) — Kenyan Shilling'],
                      ['USD|$', 'USD ($) — US Dollar'],
                      ['EUR|€', 'EUR (€) — Euro'],
                      ['GBP|£', 'GBP (£) — British Pound'],
                      ['CAD|CA$', 'CAD (CA$) — Canadian Dollar'],
                      ['AUD|A$', 'AUD (A$) — Australian Dollar'],
                      ['INR|₹', 'INR (₹) — Indian Rupee'],
                    ].map(([val, lbl]) => `<option value="${esc(val)}" ${w.currency_preset === val ? 'selected' : ''}>${esc(lbl)}</option>`).join('')}
                  </select>
                </div>
                <div class="form-field">
                  <label>Default Tax Rate (%)</label>
                  <input class="input" type="number" step="0.1" min="0" max="100" name="default_tax_rate" value="${esc(w.default_tax_rate)}" />
                </div>
                <div class="form-field">
                  <label>Admin Full Name</label>
                  <input class="input" name="full_name" required value="${esc(w.full_name)}" placeholder="Alex Morgan" />
                </div>
                <div class="form-field">
                  <label>Admin Email</label>
                  <input class="input" type="email" name="email" required value="${esc(w.email)}" placeholder="admin@company.com" />
                </div>
                <div class="form-field full">
                  <label>Admin Password (min 8 chars)</label>
                  <input class="input" type="password" name="password" required minlength="8" value="${esc(w.password)}" placeholder="••••••••" />
                </div>
                <div class="form-field full" style="margin-top: 6px;">
                  <button type="submit" class="btn btn-primary" style="width: 100%; padding: 11px;">Continue: Choose Business Modules →</button>
                </div>
              </form>
            </div>
          </div>
        `;

        const formEl = document.getElementById('setup-step1-form');
        const syncWizardDraft = () => {
          const fd = new FormData(formEl);
          w.company_name = String(fd.get('company_name') || '').trim();
          w.currency_preset = String(fd.get('currency_preset') || 'KES|Ksh ');
          w.default_tax_rate = String(fd.get('default_tax_rate') || '0');
          w.full_name = String(fd.get('full_name') || '').trim();
          w.email = String(fd.get('email') || '').trim();
          w.password = String(fd.get('password') || '');
        };

        const fileInput = document.getElementById('setup-logo-input');
        const pickLogo = () => fileInput.click();
        document.getElementById('setup-logo-upload-btn').onclick = pickLogo;
        document.getElementById('setup-logo-preview').onclick = pickLogo;
        fileInput.onchange = async (e) => {
          const file = e.target.files?.[0];
          if (!file) return;
          syncWizardDraft();
          try {
            w.logo_data_url = await readLogoFileToDataUrl(file);
            toast('Business logo uploaded!', 'success');
            renderAuthScreen();
          } catch (err) {
            toast(err.message, 'error');
          }
        };
        document.getElementById('setup-logo-remove-btn')?.addEventListener('click', () => {
          syncWizardDraft();
          w.logo_data_url = '';
          renderAuthScreen();
        });

        formEl.onsubmit = (e) => {
          e.preventDefault();
          syncWizardDraft();
          w.step = 2;
          renderAuthScreen();
        };
        return;
      }

      // Step 2: Explicit Business Module Picker (only selected modules will be installed!)
      const selectedSet = new Set(w.selectedModules);
      if (w.selectedModules.length > 0 && !selectedSet.has(w.primaryModule)) {
        w.primaryModule = w.selectedModules[0];
      }

      app.innerHTML = `
        <div class="auth-page">
          <div class="auth-card" style="max-width:760px;">
            <div class="auth-brand">
              <img src="${esc(w.logo_data_url || '/assets/logo.png')}" alt="Business logo" class="brand-logo ${w.logo_data_url ? 'is-custom' : ''}" />
              <div>
                <h1>${esc(w.company_name || 'Bizzy')}</h1>
                <p>Choose only the business apps you need — you can install or remove apps anytime</p>
              </div>
            </div>
            <div class="wizard-steps">
              <div class="wizard-step done"><span class="wizard-step-num">✓</span> Business &amp; Account</div>
              <div class="wizard-divider"></div>
              <div class="wizard-step active"><span class="wizard-step-num">2</span> Choose Your Modules</div>
            </div>
            <div style="display:flex;justify-content:space-between;align-items:baseline;gap:12px;flex-wrap:wrap;margin-bottom:14px;">
              <div>
                <h2 class="auth-title" style="margin-bottom:4px;">Which business modules do you run?</h2>
                <p class="auth-subtitle" style="margin-bottom:0;">Select one primary module and any extra modules you want to combine (e.g. Hotel + Restaurant).</p>
              </div>
              <span class="badge ${w.selectedModules.length > 0 ? 'badge-sky' : 'badge-amber'}">${w.selectedModules.length} selected</span>
            </div>

            <div class="setup-module-grid" style="margin-bottom:16px;">
              ${mods.map((m) => {
                const isSel = selectedSet.has(m.id);
                const isPrim = isSel && w.primaryModule === m.id;
                return `
                  <button type="button" class="setup-app-card ${isSel ? 'selected' : ''}" data-pick-mod="${esc(m.id)}">
                    <div class="setup-app-icon" style="background:${m.accent};">${m.icon}</div>
                    <div style="min-width:0;flex:1;">
                      <div style="display:flex;align-items:center;gap:6px;flex-wrap:wrap;">
                        <strong style="font-size:13.5px;">${esc(m.name)}</strong>
                        ${isPrim ? '<span class="badge badge-primary" style="font-size:10px;padding:1px 6px;">Primary</span>' : ''}
                      </div>
                      <div style="font-size:12px;color:var(--text-muted);line-height:1.35;margin-top:3px;">${esc(m.tagline)}</div>
                    </div>
                    <div class="setup-app-check">${isSel ? '✓' : ''}</div>
                  </button>
                `;
              }).join('')}
            </div>

            ${w.selectedModules.length > 1 ? `
              <div class="form-field" style="margin-bottom:14px;max-width:340px;">
                <label>Primary Business Module</label>
                <select class="select" id="step2-primary-sel">
                  ${w.selectedModules.map((mid) => {
                    const m = window.BizzyModules.getMeta(mid);
                    return `<option value="${esc(mid)}" ${w.primaryModule === mid ? 'selected' : ''}>${esc(m.name)}</option>`;
                  }).join('')}
                </select>
              </div>
            ` : ''}

            <div style="display:flex;justify-content:space-between;gap:10px;margin-top:6px;">
              <button type="button" class="btn btn-secondary" id="step2-back">← Back</button>
              <button type="button" class="btn btn-primary" id="step2-launch" ${w.selectedModules.length === 0 ? 'disabled' : ''} style="padding:10px 22px;">
                ${w.selectedModules.length === 0
                  ? 'Select at least 1 module to continue'
                  : `Launch Workspace (${w.selectedModules.length} module${w.selectedModules.length === 1 ? '' : 's'}) →`}
              </button>
            </div>
          </div>
        </div>
      `;

      app.querySelectorAll('[data-pick-mod]').forEach((card) => {
        card.onclick = () => {
          const mid = card.dataset.pickMod;
          if (selectedSet.has(mid)) {
            w.selectedModules = w.selectedModules.filter((x) => x !== mid);
            if (w.primaryModule === mid) w.primaryModule = w.selectedModules[0] || '';
          } else {
            w.selectedModules.push(mid);
            if (!w.primaryModule) w.primaryModule = mid;
          }
          renderAuthScreen();
        };
      });

      document.getElementById('step2-primary-sel')?.addEventListener('change', (e) => {
        w.primaryModule = e.target.value;
        renderAuthScreen();
      });
      document.getElementById('step2-back').onclick = () => {
        w.step = 1;
        renderAuthScreen();
      };
      document.getElementById('step2-launch').onclick = async (e) => {
        if (w.selectedModules.length === 0) return;
        const btn = e.currentTarget;
        const [currency_code, currency_symbol] = w.currency_preset.split('|');
        btn.disabled = true;
        btn.textContent = 'Setting up your workspace...';
        try {
          const data = await api('/auth/setup', {
            method: 'POST',
            body: JSON.stringify({
              company_name: w.company_name,
              logo_data_url: w.logo_data_url || '',
              currency_code,
              currency_symbol,
              default_tax_rate: parseFloat(w.default_tax_rate || '0') || 0,
              primary_module: w.primaryModule || w.selectedModules[0],
              enabled_modules: w.selectedModules,
              full_name: w.full_name,
              email: w.email,
              password: w.password,
              load_demo_data: false,
            }),
          });
          state.needsSetup = false;
          state.authenticated = true;
          state.user = data.user;
          state.settings = data.settings;
          state.route = 'apps';
          window.location.hash = 'apps';
          connectLiveEvents();
          toast(`Workspace ready with ${data.settings.enabled_modules.length} module(s)!`, 'success');
          await refreshCurrentRoute();
        } catch (err) {
          toast(err.message, 'error');
          btn.disabled = false;
          btn.textContent = `Launch Workspace (${w.selectedModules.length} module${w.selectedModules.length === 1 ? '' : 's'}) →`;
        }
      };
      return;
    }

    app.innerHTML = `
      <div class="auth-page">
        <div class="auth-card">
          <div class="auth-brand">
            <img src="${esc(businessLogoSrc())}" alt="${esc(state.settings.company_name || 'Bizzy')} logo" class="brand-logo ${hasCustomLogo() ? 'is-custom' : ''}" />
            <div>
              <h1>${esc(state.settings.company_name || 'Bizzy')}</h1>
              <p>Powered by Bizzy Open-Source BMS</p>
            </div>
          </div>
          <h2 class="auth-title">Sign in</h2>
          <p class="auth-subtitle">Access your financial overview, billing, inventory, and operations.</p>
          <form id="login-form" class="form-grid">
            <div class="form-field full">
              <label>Email</label>
              <input class="input" type="email" name="email" required autocomplete="username" placeholder="you@company.com" />
            </div>
            <div class="form-field full">
              <label>Password</label>
              <input class="input" type="password" name="password" required autocomplete="current-password" placeholder="••••••••" />
            </div>
            <div class="form-field full" style="margin-top: 4px;">
              <button type="submit" class="btn btn-primary" style="width: 100%; padding: 11px;">Sign In</button>
            </div>
          </form>
        </div>
      </div>
    `;

    document.getElementById('login-form').onsubmit = async (e) => {
      e.preventDefault();
      const fd = new FormData(e.target);
      const btn = e.target.querySelector('button[type="submit"]');
      btn.disabled = true;
      btn.textContent = 'Signing in...';
      try {
        const data = await api('/auth/login', {
          method: 'POST',
          body: JSON.stringify({
            email: fd.get('email'),
            password: fd.get('password'),
          }),
        });
        state.authenticated = true;
        state.user = data.user;
        state.settings = data.settings;
        connectLiveEvents();
        toast(`Signed in as ${data.user.full_name}`, 'success');
        await refreshCurrentRoute();
      } catch (err) {
        toast(err.message, 'error');
        btn.disabled = false;
        btn.textContent = 'Sign In';
      }
    };
  }

  // --- Odoo-Style Context Switcher Screen (#apps) ---

  function renderAppSwitcherScreen() {
    const app = document.getElementById('app');
    const theme = document.documentElement.getAttribute('data-theme') || 'light';
    const enabledMods = state.settings.enabled_modules || [];
    const totalCatalogMods = window.BizzyModules?.CATALOG?.length || 0;
    const isAdmin = state.user?.role === 'admin';
    const acc = state.dashboard?.money_accounts;
    const k = state.dashboard?.kpis;
    const modStats = state.dashboard?.module_stats || {};
    const overdueCount = k?.overdue_invoice_count || 0;
    const lowStockCount = k?.low_stock_count || 0;
    const openTasksCount = k?.open_tasks_count || 0;

    const coreApps = [
      { route: 'dashboard', label: 'Dashboard', icon: ICONS.dashboard, accent: 'linear-gradient(135deg, #1d4ed8 0%, #06b6d4 100%)', pill: '', sub: k ? `${formatMoney(k.net_profit_cents, true)} net` : '' },
      { route: 'reports', label: 'P&L Reports', icon: ICONS.reports, accent: 'linear-gradient(135deg, #0369a1 0%, #0ea5e9 100%)', pill: '', sub: '' },
      { route: 'simulator', label: 'Financial Simulator', icon: ICONS.simulator, accent: 'linear-gradient(135deg, #1d4ed8 0%, #0284c7 52%, #06b6d4 100%)', pill: 'What-If', sub: '6 decision paths' },
      { route: 'invoices', label: 'Invoices', icon: ICONS.invoices, accent: 'linear-gradient(135deg, #1e40af 0%, #3b82f6 100%)', pill: overdueCount > 0 ? `${overdueCount} due` : '', sub: k && k.total_invoices_count > 0 ? `${k.total_invoices_count} total` : '' },
      { route: 'transactions', label: 'Money & Ledger', icon: ICONS.transactions, accent: 'linear-gradient(135deg, #0f766e 0%, #06b6d4 100%)', pill: '', sub: k && k.total_transactions_count > 0 ? `${k.total_transactions_count} entries` : '' },
      { route: 'contacts', label: 'Contacts (CRM)', icon: ICONS.contacts, accent: 'linear-gradient(135deg, #0284c7 0%, #22d3ee 100%)', pill: '', sub: k && k.total_contacts_count > 0 ? `${k.total_contacts_count} saved` : '' },
      { route: 'products', label: 'Inventory', icon: ICONS.products, accent: 'linear-gradient(135deg, #1d4ed8 0%, #0284c7 100%)', pill: lowStockCount > 0 ? `${lowStockCount} low` : '', sub: k && k.total_products_count > 0 ? `${k.total_products_count} items` : '' },
      { route: 'tasks', label: 'Tasks', icon: ICONS.tasks, accent: 'linear-gradient(135deg, #0e7490 0%, #22d3ee 100%)', pill: openTasksCount > 0 ? `${openTasksCount} open` : '', sub: '' },
      { route: 'apps_store', label: 'Apps', icon: ICONS.apps, accent: 'linear-gradient(135deg, #2563eb 0%, #06b6d4 100%)', pill: `${enabledMods.length}/${totalCatalogMods}`, sub: '' },
      { route: 'doc_studio', label: 'Document Studio', icon: ICONS.docStudio, accent: 'linear-gradient(135deg, #7c3aed 0%, #0284c7 100%)', pill: 'Editor', sub: 'A4, 80mm & custom' },
      { route: 'settings', label: 'Settings', icon: ICONS.settings, accent: 'linear-gradient(135deg, #334155 0%, #475569 100%)', pill: '', sub: '' },
    ];

    const q = (state.switcherQuery || '').trim().toLowerCase();
    const myModTiles = enabledMods
      .map((mid) => window.BizzyModules.getMeta(mid))
      .filter((m) => !q || m.name.toLowerCase().includes(q) || m.shortName.toLowerCase().includes(q) || m.tagline.toLowerCase().includes(q));
    const coreTiles = coreApps.filter((c) => !q || c.label.toLowerCase().includes(q));

    app.innerHTML = `
      <div class="switcher-page">
        <header class="switcher-topbar">
          <div class="switcher-brand">
            <img src="${esc(businessLogoSrc())}" alt="${esc(state.settings.company_name || 'Bizzy')}" class="brand-logo ${hasCustomLogo() ? 'is-custom' : ''}" />
            <div>
              <div style="font-weight:800;font-size:15.5px;letter-spacing:-0.01em;">${esc(state.settings.company_name || 'Bizzy')}</div>
              <div style="font-size:12px;color:var(--text-muted);">App Switcher · ${enabledMods.length} business module${enabledMods.length === 1 ? '' : 's'} installed</div>
            </div>
          </div>
          <div style="display:flex;align-items:center;gap:10px;flex-wrap:wrap;">
            <span class="live-pill ${state.liveConnected ? 'connected' : ''}" data-live-pill title="Real-time database sync">
              <span class="live-dot"></span>
              <span data-live-label>${state.liveConnected ? 'Live DB' : 'Connecting...'}</span>
            </span>
            ${acc ? `
              <button class="btn btn-secondary btn-sm num" id="sw-money-btn" title="Move Money">
                Total: <strong>${esc(formatMoney(acc.total_cents))}</strong> · Cash ${esc(formatMoney(acc.cash_cents, true))} · M-Pesa ${esc(formatMoney(acc.mpesa_cents, true))}
              </button>
            ` : ''}
            <button class="btn btn-secondary btn-sm" id="sw-theme-btn">${theme === 'dark' ? ICONS.sun : ICONS.moon} ${theme === 'dark' ? 'Light' : 'Dark'}</button>
            <div class="avatar" title="${esc(state.user?.full_name)}">${esc(initials(state.user?.full_name))}</div>
            <button class="btn btn-ghost btn-sm" id="sw-logout-btn">${ICONS.logout} Exit</button>
          </div>
        </header>

        <main class="switcher-main">
          <div class="switcher-hero">
            <h1>Switch Business Context</h1>
            <p>Pick an app below to jump into its focused workspace, or press <kbd style="padding:2px 6px;border-radius:5px;border:1px solid var(--border-strong);background:var(--surface);font-size:12px;">Alt+A</kbd> anytime to return here.</p>
            <div class="switcher-search">
              <span class="switcher-search-icon">${ICONS.search}</span>
              <input id="switcher-search-input" type="search" placeholder="Search your apps &amp; modules..." value="${esc(state.switcherQuery)}" autofocus />
            </div>
          </div>

          <section>
            <h2 class="switcher-section-title">
              <span>Your Business Modules (${myModTiles.length})</span>
              ${isAdmin ? '<button class="btn btn-ghost btn-sm" data-launch="apps_store">+ Manage / Install Apps →</button>' : ''}
            </h2>
            <div class="app-launcher-grid">
              ${myModTiles.map((m) => {
                const liveStat = modStats[m.id];
                const pillText = liveStat?.badge || (state.settings.primary_module === m.id ? 'Primary' : '');
                const subText = liveStat?.badge && state.settings.primary_module === m.id ? 'Primary' : '';
                return `
                  <button type="button" class="app-tile" data-launch="mod_${esc(m.id)}">
                    ${pillText ? `<span class="app-tile-pill">${esc(pillText)}</span>` : ''}
                    <div class="app-tile-icon" style="background:${m.accent};">${m.icon}</div>
                    <span class="app-tile-label">${esc(m.shortName)}</span>
                    ${subText ? `<span class="app-tile-sub">${esc(subText)}</span>` : ''}
                  </button>
                `;
              }).join('')}
              ${isAdmin && !q ? `
                <button type="button" class="app-tile" data-launch="apps_store">
                  <div class="app-tile-icon add-more">${ICONS.plus}</div>
                  <span class="app-tile-label">Install Apps</span>
                </button>
              ` : ''}
            </div>
          </section>

          <section>
            <h2 class="switcher-section-title">
              <span>Core Business Suite</span>
            </h2>
            <div class="app-launcher-grid">
              ${coreTiles.map((c) => `
                <button type="button" class="app-tile" data-launch="${esc(c.route)}">
                  ${c.pill ? `<span class="app-tile-pill">${esc(c.pill)}</span>` : ''}
                  <div class="app-tile-icon" style="background:${c.accent};">${c.icon}</div>
                  <span class="app-tile-label">${esc(c.label)}</span>
                  ${c.sub ? `<span class="app-tile-sub num">${esc(c.sub)}</span>` : ''}
                </button>
              `).join('')}
            </div>
          </section>
        </main>
      </div>
    `;

    app.querySelectorAll('[data-launch]').forEach((b) => {
      b.onclick = () => {
        state.switcherQuery = '';
        navigate(b.dataset.launch);
      };
    });
    document.getElementById('sw-money-btn')?.addEventListener('click', () => window.BizzyModules.openMoveMoneyModal(moduleCtx()));
    document.getElementById('sw-theme-btn').onclick = toggleTheme;
    document.getElementById('sw-logout-btn').onclick = async () => {
      await api('/auth/logout', { method: 'POST' });
      disconnectLiveEvents();
      state.authenticated = false;
      state.user = null;
      state.dashboard = null;
      toast('Signed out.');
      render();
    };
    const searchInput = document.getElementById('switcher-search-input');
    searchInput.oninput = (e) => {
      state.switcherQuery = e.target.value;
      renderAppSwitcherScreen();
      const nextInput = document.getElementById('switcher-search-input');
      if (nextInput) {
        nextInput.focus();
        nextInput.setSelectionRange(state.switcherQuery.length, state.switcherQuery.length);
      }
    };
    searchInput.onkeydown = (e) => {
      if (e.key === 'Enter') {
        const firstTile = app.querySelector('[data-launch]');
        if (firstTile) firstTile.click();
      }
    };
  }

  // --- Shell & Context-Aware Navigation ---

  function pageMeta(route) {
    if (route === 'apps_store') {
      return ['Bizzy Apps', 'Install or remove industry modules — only installed apps appear in your workspace'];
    }
    if (route.startsWith('mod_') && window.BizzyModules) {
      const m = window.BizzyModules.getMeta(route.slice(4));
      return [m.name, m.tagline];
    }
    const map = {
      dashboard: ['Dashboard & Financial Overview', 'Real-time KPIs, Cash/M-Pesa/Bank accounts, revenue vs. expenses & alerts'],
      reports: ['Financial Statements & P&L', 'Profit & Loss summary, tax breakdown, and monthly performance'],
      simulator: ['Financial Simulator', 'Adaptive cash-flow decision pathways, 12-month stress testing & readiness scoring'],
      invoices: ['Invoices & Billing', 'Create, send, print, and collect customer invoices'],
      transactions: ['Expenses & Cash Flow Ledger', 'Track every Cash, M-Pesa & Bank inflow and outgoing expense'],
      contacts: ['Contacts & CRM', 'Customers, suppliers, trade credit limits & outstanding balances'],
      products: ['Products & Inventory', 'Catalog pricing, wholesale packs, variants & stock levels'],
      tasks: ['Tasks & Operations', 'Track follow-ups, reorders, and operational milestones'],
      doc_studio: ['Document Studio', 'Visual drag-and-drop designer for Invoices, PoS Receipts, Waybills, Payslips & Passes (A4, A5, 80mm, 58mm & Custom)'],
      settings: ['Workspace Settings', 'Identity, appearance, localization, tax, PoS behavior, templates, team & backups'],
    };
    return map[route] || map.dashboard;
  }

  function render() {
    if (!state.authenticated) {
      renderAuthScreen();
      return;
    }

    if (state.route === 'apps') {
      renderAppSwitcherScreen();
      return;
    }

    const theme = document.documentElement.getAttribute('data-theme') || 'light';
    const [title, subtitle] = pageMeta(state.route);
    const overdueCount = state.dashboard?.kpis?.overdue_invoice_count || 0;
    const lowStockCount = state.dashboard?.kpis?.low_stock_count || 0;
    const enabledMods = state.settings.enabled_modules || [];
    const isModContext = state.route.startsWith('mod_');
    const activeModId = isModContext ? state.route.slice(4) : null;
    const activeModMeta = activeModId ? window.BizzyModules.getMeta(activeModId) : null;
    const activeModTab = activeModId ? window.BizzyModules.getActiveTab(activeModId) : '';
    const otherMods = enabledMods.filter((mid) => mid !== activeModId);

    const sidebarNavHtml = isModContext && activeModMeta
      ? `
        <div class="context-banner">
          <div class="context-banner-icon" style="background:${activeModMeta.accent};">${activeModMeta.icon}</div>
          <div style="min-width:0;flex:1;">
            <div style="font-size:13px;font-weight:700;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${esc(activeModMeta.shortName)}</div>
            <div style="font-size:11px;color:var(--text-muted);">Active Context</div>
          </div>
          <button class="btn btn-ghost btn-sm" data-nav="apps" title="Switch App" style="padding:4px 7px;font-size:11px;">Switch</button>
        </div>
        <nav class="sidebar-nav">
          <div>
            <div class="nav-section-label">${esc(activeModMeta.shortName)} Views</div>
            <div class="nav-list">
              ${activeModMeta.subNav.map((sn) => `
                <button class="nav-item ${activeModTab === sn.id ? 'active' : ''}" data-mod-subnav="${esc(sn.id)}">
                  ${activeModMeta.icon}
                  <span>${esc(sn.label)}</span>
                </button>
              `).join('')}
            </div>
          </div>
          ${otherMods.length > 0 ? `
            <div>
              <div class="nav-section-label">Switch Module</div>
              <div class="nav-list">
                ${otherMods.map((mid) => {
                  const meta = window.BizzyModules.getMeta(mid);
                  return navBtn(`mod_${mid}`, meta.shortName, meta.icon);
                }).join('')}
              </div>
            </div>
          ` : ''}
          <div>
            <div class="nav-section-label">Shared Finance &amp; HQ</div>
            <div class="nav-list">
              ${navBtn('dashboard', 'Dashboard', ICONS.dashboard)}
              ${navBtn('simulator', 'Financial Simulator', ICONS.simulator, 'What-If', 'badge-sky')}
              ${navBtn('transactions', 'Money & Ledger', ICONS.transactions)}
              ${navBtn('invoices', 'Invoices', ICONS.invoices, overdueCount > 0 ? `${overdueCount}` : '')}
              ${navBtn('products', 'Inventory', ICONS.products, lowStockCount > 0 ? `${lowStockCount}` : '')}
              ${navBtn('doc_studio', 'Document Studio', ICONS.docStudio, 'PDF')}
              ${navBtn('apps_store', 'Bizzy Apps', ICONS.apps)}
              ${navBtn('settings', 'Settings', ICONS.settings)}
            </div>
          </div>
        </nav>
      `
      : `
        <nav class="sidebar-nav">
          <div>
            <div class="nav-section-label">Financials</div>
            <div class="nav-list">
              ${navBtn('dashboard', 'Dashboard', ICONS.dashboard)}
              ${navBtn('reports', 'P&L & Reports', ICONS.reports)}
              ${navBtn('simulator', 'Financial Simulator', ICONS.simulator, 'What-If', 'badge-sky')}
            </div>
          </div>
          <div>
            <div class="nav-section-label">Your Modules (${enabledMods.length})</div>
            <div class="nav-list">
              ${enabledMods.map((mid) => {
                const meta = window.BizzyModules.getMeta(mid);
                const isPrim = state.settings.primary_module === mid;
                return navBtn(`mod_${mid}`, meta.shortName, meta.icon, isPrim ? 'Primary' : '', isPrim ? 'badge-sky' : '');
              }).join('')}
            </div>
          </div>
          <div>
            <div class="nav-section-label">Core Operations</div>
            <div class="nav-list">
              ${navBtn('invoices', 'Invoices', ICONS.invoices, overdueCount > 0 ? `${overdueCount}` : '')}
              ${navBtn('transactions', 'Money & Ledger', ICONS.transactions)}
              ${navBtn('contacts', 'Contacts (CRM)', ICONS.contacts)}
              ${navBtn('products', 'Inventory', ICONS.products, lowStockCount > 0 ? `${lowStockCount}` : '')}
              ${navBtn('tasks', 'Tasks', ICONS.tasks)}
            </div>
          </div>
          <div>
            <div class="nav-section-label">Workspace</div>
            <div class="nav-list">
              ${navBtn('doc_studio', 'Document Studio', ICONS.docStudio, 'Editor', 'badge-sky')}
              ${navBtn('apps_store', 'Bizzy Apps', ICONS.apps)}
              ${navBtn('settings', 'Settings', ICONS.settings)}
            </div>
          </div>
        </nav>
      `;

    const app = document.getElementById('app');
    app.innerHTML = `
      <div class="shell">
        <div class="sidebar-scrim ${state.sidebarOpen ? 'open' : ''}" id="sidebar-scrim"></div>
        <aside class="sidebar ${state.sidebarOpen ? 'open' : ''}">
          <div class="sidebar-header">
            <button class="waffle-btn" id="open-app-switcher-btn" title="App Switcher (Alt+A)" aria-label="App Switcher">
              ${ICONS.waffle}
            </button>
            <img src="${esc(businessLogoSrc())}" alt="${esc(state.settings.company_name || 'Bizzy')}" class="brand-logo ${hasCustomLogo() ? 'is-custom' : ''}" style="width:36px;height:36px;" />
            <div class="brand-meta">
              <div class="brand-name">${esc(state.settings.company_name || 'Bizzy')}</div>
              <div class="brand-sub">Bizzy · ${esc(state.settings.currency_code)}</div>
            </div>
          </div>
          ${sidebarNavHtml}
          <div class="sidebar-footer">
            <div class="user-pill">
              <div class="avatar">${esc(initials(state.user?.full_name))}</div>
              <div class="user-info">
                <div class="user-name">${esc(state.user?.full_name)}</div>
                <div class="user-role">${esc(state.user?.role)}</div>
              </div>
            </div>
            <div class="footer-actions">
              <button class="btn btn-secondary btn-sm" id="theme-toggle-btn" title="Toggle theme">
                ${theme === 'dark' ? ICONS.sun : ICONS.moon} ${theme === 'dark' ? 'Light' : 'Dark'}
              </button>
              <button class="btn btn-ghost btn-sm" id="logout-btn" title="Sign out">
                ${ICONS.logout} Exit
              </button>
            </div>
          </div>
        </aside>

        <div class="main-area">
          <header class="topbar">
            <div class="topbar-left">
              <button class="menu-btn" id="mobile-menu-btn" aria-label="Menu">${ICONS.menu}</button>
              <button type="button" class="topbar-brand-btn" id="topbar-brand-btn" title="${esc(state.settings.company_name || 'Bizzy')} — Switch Apps">
                <img src="${esc(businessLogoSrc())}" alt="${esc(state.settings.company_name || 'Bizzy')}" class="brand-logo topbar-brand-logo ${hasCustomLogo() ? 'is-custom' : ''}" />
                <span>${esc(state.settings.company_name || 'Bizzy')}</span>
              </button>
              <select class="context-select" id="topbar-context-switch" aria-label="Switch business context">
                <option value="apps">⊞ All Apps (Home)</option>
                <option value="dashboard" ${!isModContext && state.route !== 'apps_store' ? 'selected' : ''}>Finance &amp; Core HQ</option>
                ${enabledMods.map((mid) => {
                  const meta = window.BizzyModules.getMeta(mid);
                  return `<option value="mod_${esc(mid)}" ${state.route === `mod_${mid}` ? 'selected' : ''}>${esc(meta.name)}</option>`;
                }).join('')}
                <option value="doc_studio" ${state.route === 'doc_studio' ? 'selected' : ''}>🎨 Document Studio</option>
                <option value="apps_store" ${state.route === 'apps_store' ? 'selected' : ''}>+ Bizzy Apps Store</option>
                <option value="settings" ${state.route === 'settings' ? 'selected' : ''}>⚙ Workspace Settings</option>
              </select>
              <div class="page-heading">
                <h1>${esc(title)}</h1>
                <p>${esc(subtitle)}</p>
              </div>
            </div>
            <div class="topbar-actions">
              ${state.settings.preferences?.appearance?.show_live_badge !== false ? `
                <span class="live-pill ${state.liveConnected ? 'connected' : ''}" data-live-pill title="Real-time database sync">
                  <span class="live-dot"></span>
                  <span data-live-label>${state.liveConnected ? 'Live DB' : 'Connecting...'}</span>
                </span>
              ` : ''}
              ${state.settings.preferences?.appearance?.show_quick_actions !== false ? `
                <button class="btn btn-secondary btn-sm" id="quick-collect-btn">📲 Collect / STK</button>
                <button class="btn btn-secondary btn-sm" id="quick-move-money-btn">⇄ Move Money</button>
                <button class="btn btn-secondary btn-sm" id="quick-expense-btn">${ICONS.plus} Expense</button>
                <button class="btn btn-primary btn-sm" id="quick-invoice-btn">${ICONS.plus} New Invoice</button>
              ` : ''}
            </div>
          </header>

          <main class="content" id="view-root"></main>
        </div>
      </div>
    `;

    // Wire shell handlers
    document.getElementById('open-app-switcher-btn').onclick = () => navigate('apps');
    document.getElementById('topbar-brand-btn').onclick = () => navigate('apps');
    document.getElementById('topbar-context-switch').onchange = (e) => navigate(e.target.value);
    document.querySelectorAll('[data-nav]').forEach((btn) => {
      btn.onclick = () => navigate(btn.dataset.nav);
    });
    document.querySelectorAll('[data-mod-subnav]').forEach((btn) => {
      btn.onclick = () => {
        if (!activeModId) return;
        window.BizzyModules.setActiveTab(activeModId, btn.dataset.modSubnav);
        render();
      };
    });
    document.getElementById('theme-toggle-btn').onclick = toggleTheme;
    document.getElementById('logout-btn').onclick = async () => {
      await api('/auth/logout', { method: 'POST' });
      disconnectLiveEvents();
      state.authenticated = false;
      state.user = null;
      state.dashboard = null;
      toast('Signed out.');
      render();
    };
    document.getElementById('mobile-menu-btn').onclick = () => {
      state.sidebarOpen = !state.sidebarOpen;
      render();
    };
    document.getElementById('sidebar-scrim').onclick = () => {
      state.sidebarOpen = false;
      render();
    };
    document.getElementById('quick-collect-btn')?.addEventListener('click', () => window.BizzyPayments?.openCollectModal(moduleCtx()));
    document.getElementById('quick-move-money-btn')?.addEventListener('click', () => window.BizzyModules.openMoveMoneyModal(moduleCtx()));
    document.getElementById('quick-expense-btn')?.addEventListener('click', () => openTransactionModal(null, 'expense'));
    document.getElementById('quick-invoice-btn')?.addEventListener('click', () => openInvoiceModal(null));

    const viewRoot = document.getElementById('view-root');
    if (state.route === 'apps_store' && window.BizzyModules) {
      window.BizzyModules.renderAppsStore(viewRoot, moduleCtx());
      return;
    }
    if (state.route.startsWith('mod_') && window.BizzyModules) {
      window.BizzyModules.renderModuleRoute(state.route.slice(4), viewRoot, moduleCtx());
      return;
    }
    switch (state.route) {
      case 'dashboard': renderDashboardView(viewRoot); break;
      case 'reports': renderReportsView(viewRoot); break;
      case 'simulator':
        if (window.BizzySimulator) window.BizzySimulator.render(viewRoot, moduleCtx());
        break;
      case 'doc_studio':
        if (window.BizzyDocStudio) window.BizzyDocStudio.render(viewRoot, moduleCtx());
        break;
      case 'invoices': renderInvoicesView(viewRoot); break;
      case 'transactions': renderTransactionsView(viewRoot); break;
      case 'contacts': renderContactsView(viewRoot); break;
      case 'products': renderProductsView(viewRoot); break;
      case 'tasks': renderTasksView(viewRoot); break;
      case 'settings': renderSettingsView(viewRoot); break;
    }
  }

  function navBtn(route, label, icon, badge = '', badgeStyle = '') {
    return `
      <button class="nav-item ${state.route === route ? 'active' : ''}" data-nav="${route}">
        ${icon}
        <span>${esc(label)}</span>
        ${badge ? `<span class="${badgeStyle ? `badge ${badgeStyle}` : 'nav-badge'}" style="${badgeStyle ? 'margin-left:auto;font-size:10px;padding:1px 6px;' : ''}">${esc(badge)}</span>` : ''}
      </button>
    `;
  }

  // --- View 1: Dashboard & Financial Overview ---

  function renderDashboardView(root) {
    const d = state.dashboard;
    if (!d) {
      root.innerHTML = '<div class="empty-state">Loading financial overview...</div>';
      return;
    }
    const k = d.kpis;
    const acc = d.money_accounts || { cash_cents: 0, mpesa_cents: 0, bank_cents: 0, total_cents: k.total_cash_balance_cents };
    const enabledMods = state.settings.enabled_modules || [];
    const revDelta = formatDelta(k.revenue_change_pct, false);
    const expDelta = formatDelta(k.expenses_change_pct, true);

    root.innerHTML = `
      <section class="money-strip">
        <div class="money-pill total">
          <div>
            <div class="money-pill-label">Total Business Money</div>
            <div class="money-pill-val num">${esc(formatMoney(acc.total_cents))}</div>
          </div>
          <button class="btn btn-sm" style="background:rgba(255,255,255,0.18);color:#fff;border:1px solid rgba(255,255,255,0.28);" id="dash-move-money">⇄ Move</button>
        </div>
        <div class="money-pill">
          <div>
            <div class="money-pill-label">Cash Drawer</div>
            <div class="money-pill-val num">${esc(formatMoney(acc.cash_cents))}</div>
          </div>
          <span class="badge badge-emerald">Cash</span>
        </div>
        <div class="money-pill">
          <div>
            <div class="money-pill-label">M-Pesa Till</div>
            <div class="money-pill-val num">${esc(formatMoney(acc.mpesa_cents))}</div>
          </div>
          <span class="badge badge-sky">M-Pesa</span>
        </div>
        <div class="money-pill">
          <div>
            <div class="money-pill-label">Bank Account</div>
            <div class="money-pill-val num">${esc(formatMoney(acc.bank_cents))}</div>
          </div>
          <span class="badge badge-primary">Bank</span>
        </div>
      </section>

      <div class="toolbar">
        <div class="segmented" role="tablist" aria-label="Reporting period">
          ${periodBtn('this_month', 'This Month')}
          ${periodBtn('last_3_months', 'Last 3 Months')}
          ${periodBtn('last_6_months', 'Last 6 Months')}
          ${periodBtn('ytd', 'Year to Date')}
          ${periodBtn('all_time', 'All Time')}
        </div>
        <div class="filter-group">
          <select class="select" id="dash-module-filter" style="width:auto;">
            <option value="all" ${state.moduleFilter === 'all' ? 'selected' : ''}>All Industry Modules</option>
            ${enabledMods.map((mid) => {
              const meta = window.BizzyModules.getMeta(mid);
              return `<option value="${esc(mid)}" ${state.moduleFilter === mid ? 'selected' : ''}>${esc(meta.shortName)}</option>`;
            }).join('')}
            <option value="general" ${state.moduleFilter === 'general' ? 'selected' : ''}>General / Shared</option>
          </select>
          <span style="font-size: 12.5px; color: var(--text-muted);" class="num">
            <strong>${esc(d.start_date)}</strong> to <strong>${esc(d.end_date)}</strong>
          </span>
        </div>
      </div>

      <section class="kpi-grid">
        <div class="kpi-card">
          <div class="kpi-top">
            <span class="kpi-label">Total Revenue</span>
            <span class="kpi-icon" style="background: var(--emerald-soft); color: var(--emerald);">${ICONS.trendUp}</span>
          </div>
          <div class="kpi-value num">${esc(formatMoney(k.revenue_cents))}</div>
          <div class="kpi-meta">${revDelta} <span>vs prior period</span></div>
        </div>

        <div class="kpi-card">
          <div class="kpi-top">
            <span class="kpi-label">Total Expenses</span>
            <span class="kpi-icon" style="background: var(--rose-soft); color: var(--rose);">${ICONS.trendDown}</span>
          </div>
          <div class="kpi-value num">${esc(formatMoney(k.expenses_cents))}</div>
          <div class="kpi-meta">${expDelta} <span>vs prior period</span></div>
        </div>

        <div class="kpi-card">
          <div class="kpi-top">
            <span class="kpi-label">Net Profit</span>
            <span class="kpi-icon" style="background: var(--primary-soft); color: var(--primary);">${ICONS.wallet}</span>
          </div>
          <div class="kpi-value num" style="color: ${k.net_profit_cents >= 0 ? 'var(--emerald)' : 'var(--rose)'};">
            ${esc(formatMoney(k.net_profit_cents))}
          </div>
          <div class="kpi-meta">
            <span class="badge ${k.profit_margin_pct >= 20 ? 'badge-emerald' : k.profit_margin_pct >= 0 ? 'badge-sky' : 'badge-rose'} num">
              ${k.profit_margin_pct.toFixed(1)}% margin
            </span>
            <span>All-time cash: <strong class="num">${esc(formatMoney(k.total_cash_balance_cents))}</strong></span>
          </div>
        </div>

        <div class="kpi-card">
          <div class="kpi-top">
            <span class="kpi-label">Accounts Receivable</span>
            <span class="kpi-icon" style="background: var(--amber-soft); color: var(--amber);">${ICONS.clock}</span>
          </div>
          <div class="kpi-value num">${esc(formatMoney(k.accounts_receivable_cents))}</div>
          <div class="kpi-meta">
            ${k.overdue_invoice_count > 0
              ? `<span class="delta-down num">${k.overdue_invoice_count} overdue (${esc(formatMoney(k.overdue_receivable_cents))})</span>`
              : `<span class="delta-up">No overdue invoices</span>`}
          </div>
        </div>
      </section>

      <section class="grid-2-1">
        <div class="card">
          <div class="card-header">
            <div>
              <h2 class="card-title">Revenue vs. Expenses &amp; Net Cash Flow</h2>
              <p class="card-subtitle">Monthly financial performance with interactive breakdown</p>
            </div>
            <div class="chart-legend">
              <span><i class="legend-dot" style="background:#10b981;"></i>Revenue</span>
              <span><i class="legend-dot" style="background:#f43f5e;"></i>Expenses</span>
              <span><i class="legend-dot" style="background:#06b6d4;"></i>Net Cash Flow</span>
            </div>
          </div>
          <div class="card-body">
            <div class="chart-wrap" id="cashflow-chart-wrap">
              ${buildCashFlowChartSvg(d.monthly_cash_flow)}
              <div class="chart-tooltip" id="cashflow-tooltip"></div>
            </div>
          </div>
        </div>

        <div class="card">
          <div class="card-header">
            <div>
              <h2 class="card-title">Expenses by Category</h2>
              <p class="card-subtitle">Where operating capital went this period</p>
            </div>
          </div>
          <div class="card-body">
            ${buildExpenseDonutHtml(d.expense_by_category, k.expenses_cents)}
          </div>
        </div>
      </section>

      <section class="card">
        <div class="card-header">
          <div>
            <h2 class="card-title">Invoice Billing Pipeline</h2>
            <p class="card-subtitle">Snapshot across all active and historical invoices</p>
          </div>
          <button class="btn btn-secondary btn-sm" data-goto="invoices">Manage Invoices →</button>
        </div>
        <div class="card-body">
          ${buildInvoicePipelineHtml(d.invoice_status_summary)}
        </div>
      </section>

      <section class="grid-2">
        <div class="card">
          <div class="card-header">
            <div>
              <h2 class="card-title">Invoices Needing Attention</h2>
              <p class="card-subtitle">Overdue and open invoices awaiting payment</p>
            </div>
            <button class="btn btn-ghost btn-sm" data-goto="invoices">View all</button>
          </div>
          <div class="card-body">
            ${d.overdue_invoices.length === 0
              ? '<div class="empty-state"><p>All sent invoices are settled. Great cash collection!</p></div>'
              : `<div class="stack-list">
                  ${d.overdue_invoices.map((inv) => `
                    <div class="list-item">
                      <div class="list-item-main">
                        <div class="list-item-title">
                          <span>${esc(inv.invoice_number)}</span> · ${esc(inv.contact_name)}
                          ${statusBadge(inv.status)}
                        </div>
                        <div class="list-item-sub num">Due ${esc(inv.due_date)} · Total ${esc(formatMoney(inv.total_cents))}</div>
                      </div>
                      <div style="display:flex;gap:6px;flex-wrap:wrap;justify-content:flex-end;">
                        <button class="btn btn-secondary btn-sm" data-dash-stk="${esc(inv.id)}">📲 STK / Pay</button>
                        <button class="btn btn-success btn-sm" data-mark-paid="${esc(inv.id)}">Mark Paid</button>
                      </div>
                    </div>
                  `).join('')}
                </div>`}
          </div>
        </div>

        <div class="card">
          <div class="card-header">
            <div>
              <h2 class="card-title">Operational Alerts</h2>
              <p class="card-subtitle">${k.low_stock_count} low-stock item(s) · ${k.open_tasks_count} open task(s) · ${k.active_customers_count} active customer(s)</p>
            </div>
            <button class="btn btn-ghost btn-sm" data-goto="products">Inventory</button>
          </div>
          <div class="card-body">
            <div class="stack-list">
              ${d.low_stock_products.slice(0, 4).map((p) => `
                <div class="list-item">
                  <div class="list-item-main">
                    <div class="list-item-title">${esc(p.name)} <span class="badge badge-amber">Low Stock</span></div>
                    <div class="list-item-sub num">SKU ${esc(p.sku)} · ${p.stock_qty} remaining (reorder at ${p.reorder_level})</div>
                  </div>
                  <button class="btn btn-secondary btn-sm" data-quick-restock="${esc(p.id)}">+10 Stock</button>
                </div>
              `).join('')}
              ${d.upcoming_tasks.slice(0, 4).map((t) => `
                <div class="list-item">
                  <div class="list-item-main">
                    <div class="list-item-title">${esc(t.title)} ${priorityBadge(t.priority)}</div>
                    <div class="list-item-sub">${t.due_date ? `Due ${esc(t.due_date)}` : 'No due date'}${t.contact_name ? ` · ${esc(t.contact_name)}` : ''}</div>
                  </div>
                  <button class="btn btn-ghost btn-sm" data-goto="tasks">Open</button>
                </div>
              `).join('')}
              ${d.low_stock_products.length === 0 && d.upcoming_tasks.length === 0
                ? '<div class="empty-state"><p>No inventory alerts or pending tasks.</p></div>'
                : ''}
            </div>
          </div>
        </div>
      </section>

      <section class="card">
        <div class="card-header">
          <div>
            <h2 class="card-title">Recent Cash Flow Activity</h2>
            <p class="card-subtitle">Latest incoming payments and outgoing expenses</p>
          </div>
          <button class="btn btn-secondary btn-sm" data-goto="transactions">Full Ledger →</button>
        </div>
        <div class="table-wrap">
          <table>
            <thead>
              <tr>
                <th>Date</th>
                <th>Description</th>
                <th>Category</th>
                <th>Method</th>
                <th class="text-right">Amount</th>
              </tr>
            </thead>
            <tbody>
              ${d.recent_transactions.length === 0
                ? '<tr><td colspan="5"><div class="empty-state"><p>No transactions recorded yet.</p></div></td></tr>'
                : d.recent_transactions.map((tx) => `
                  <tr>
                    <td class="num">${esc(tx.tx_date)}</td>
                    <td>
                      <div style="font-weight:600;">${esc(tx.description)}</div>
                      ${tx.contact_name ? `<div style="font-size:12px;color:var(--text-muted);">${esc(tx.contact_name)}</div>` : ''}
                    </td>
                    <td><span class="badge badge-muted">${esc(tx.category)}</span></td>
                    <td style="text-transform:capitalize;color:var(--text-muted);">${esc(tx.payment_method.replace(/_/g, ' '))}</td>
                    <td class="text-right num" style="font-weight:700;color:${tx.kind === 'income' ? 'var(--emerald)' : 'var(--rose)'};">
                      ${tx.kind === 'income' ? '+' : '-'}${esc(formatMoney(tx.amount_cents))}
                    </td>
                  </tr>
                `).join('')}
            </tbody>
          </table>
        </div>
      </section>
    `;

    // Wire Dashboard interactions
    document.getElementById('dash-move-money').onclick = () => window.BizzyModules.openMoveMoneyModal(moduleCtx());
    document.getElementById('dash-module-filter').onchange = async (e) => {
      state.moduleFilter = e.target.value;
      await refreshCurrentRoute();
    };
    root.querySelectorAll('[data-period]').forEach((btn) => {
      btn.onclick = async () => {
        state.period = btn.dataset.period;
        await refreshCurrentRoute();
      };
    });
    root.querySelectorAll('[data-goto]').forEach((btn) => {
      btn.onclick = () => navigate(btn.dataset.goto);
    });
    root.querySelectorAll('[data-dash-stk]').forEach((btn) => {
      btn.onclick = () => {
        const inv = d.overdue_invoices.find((x) => x.id === btn.dataset.dashStk);
        if (inv && window.BizzyPayments) window.BizzyPayments.openCollectModal(moduleCtx(), { invoice: inv });
      };
    });
    root.querySelectorAll('[data-mark-paid]').forEach((btn) => {
      btn.onclick = async () => {
        try {
          await api(`/invoices/${btn.dataset.markPaid}/status`, {
            method: 'POST',
            body: JSON.stringify({ status: 'paid', paid_date: todayIso() }),
          });
          toast('Invoice marked as paid and added to cash flow!', 'success');
          await refreshCurrentRoute();
        } catch (err) {
          toast(err.message, 'error');
        }
      };
    });
    root.querySelectorAll('[data-quick-restock]').forEach((btn) => {
      btn.onclick = async () => {
        try {
          await api(`/products/${btn.dataset.quickRestock}/adjust-stock`, {
            method: 'POST',
            body: JSON.stringify({ delta: 10 }),
          });
          toast('Added +10 units to stock.', 'success');
          await refreshCurrentRoute();
        } catch (err) {
          toast(err.message, 'error');
        }
      };
    });

    bindCashFlowTooltips(d.monthly_cash_flow);
  }

  function periodBtn(value, label) {
    return `<button type="button" data-period="${value}" class="${state.period === value ? 'active' : ''}">${esc(label)}</button>`;
  }

  function formatDelta(pct, inverseGood = false) {
    if (pct === null || pct === undefined) return '<span style="color:var(--text-soft);">—</span>';
    const isUp = pct >= 0;
    const good = inverseGood ? !isUp : isUp;
    const cls = good ? 'delta-up' : 'delta-down';
    return `<span class="${cls} num">${isUp ? '▲' : '▼'} ${Math.abs(pct).toFixed(1)}%</span>`;
  }

  function buildCashFlowChartSvg(points) {
    const hasActivity = points && points.some((p) => p.revenue_cents > 0 || p.expenses_cents > 0);
    if (!hasActivity) {
      return '<div class="empty-state"><p>No financial transactions recorded in this period yet. Record a sale, invoice payment, or expense to populate live cash flow.</p></div>';
    }
    const W = 700;
    const H = 270;
    const padL = 62;
    const padR = 20;
    const padT = 18;
    const padB = 34;
    const plotW = W - padL - padR;
    const plotH = H - padT - padB;

    const maxVal = Math.max(
      100,
      ...points.map((p) => Math.max(p.revenue_cents, p.expenses_cents, Math.abs(p.net_cents)))
    );
    const minVal = Math.min(0, ...points.map((p) => p.net_cents));
    const range = maxVal - minVal || 1;
    const yOf = (cents) => padT + plotH - ((cents - minVal) / range) * plotH;
    const zeroY = yOf(0);

    // 4 gridlines
    const ticks = 4;
    let gridSvg = '';
    for (let i = 0; i <= ticks; i++) {
      const val = minVal + (range * i) / ticks;
      const y = yOf(val);
      gridSvg += `
        <line x1="${padL}" y1="${y.toFixed(1)}" x2="${W - padR}" y2="${y.toFixed(1)}" stroke="var(--border)" stroke-dasharray="${i === 0 ? '' : '3 3'}" />
        <text x="${padL - 8}" y="${(y + 4).toFixed(1)}" text-anchor="end" font-size="11" fill="var(--text-soft)">${esc(formatMoney(val, true))}</text>
      `;
    }

    const slotW = plotW / points.length;
    const barW = Math.min(24, Math.max(8, slotW * 0.28));
    let barsSvg = '';
    const lineCoords = [];

    points.forEach((p, idx) => {
      const cx = padL + slotW * idx + slotW / 2;
      const revY = yOf(p.revenue_cents);
      const revH = Math.max(2, zeroY - revY);
      const expY = yOf(p.expenses_cents);
      const expH = Math.max(2, zeroY - expY);
      const netY = yOf(p.net_cents);
      lineCoords.push([cx, netY]);

      barsSvg += `
        <g class="cf-col" data-idx="${idx}" style="cursor:pointer;">
          <rect x="${(padL + slotW * idx).toFixed(1)}" y="${padT}" width="${slotW.toFixed(1)}" height="${plotH}" fill="transparent" />
          <rect x="${(cx - barW - 2).toFixed(1)}" y="${revY.toFixed(1)}" width="${barW.toFixed(1)}" height="${revH.toFixed(1)}" rx="4" fill="#10b981" opacity="0.88" />
          <rect x="${(cx + 2).toFixed(1)}" y="${expY.toFixed(1)}" width="${barW.toFixed(1)}" height="${expH.toFixed(1)}" rx="4" fill="#f43f5e" opacity="0.85" />
          <text x="${cx.toFixed(1)}" y="${H - 10}" text-anchor="middle" font-size="11" fill="var(--text-muted)">${esc(p.label.split(' ')[0])}</text>
        </g>
      `;
    });

    const polyPoints = lineCoords.map(([x, y]) => `${x.toFixed(1)},${y.toFixed(1)}`).join(' ');
    const dotsSvg = lineCoords
      .map(([x, y], idx) => `<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="4.2" fill="#06b6d4" stroke="var(--surface)" stroke-width="2" pointer-events="none" data-dot="${idx}"/>`)
      .join('');

    return `
      <svg viewBox="0 0 ${W} ${H}" style="width:100%;height:auto;display:block;overflow:visible;">
        ${gridSvg}
        ${barsSvg}
        <polyline fill="none" stroke="#06b6d4" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" points="${polyPoints}" pointer-events="none" />
        ${dotsSvg}
      </svg>
    `;
  }

  function bindCashFlowTooltips(points) {
    const wrap = document.getElementById('cashflow-chart-wrap');
    const tip = document.getElementById('cashflow-tooltip');
    if (!wrap || !tip) return;

    wrap.querySelectorAll('.cf-col').forEach((col) => {
      col.addEventListener('mousemove', (e) => {
        const p = points[Number(col.dataset.idx)];
        if (!p) return;
        tip.innerHTML = `
          <div style="font-weight:700;margin-bottom:4px;">${esc(p.label)}</div>
          <div style="display:flex;justify-content:space-between;gap:14px;"><span>Revenue:</span><strong class="num" style="color:#34d399;">${esc(formatMoney(p.revenue_cents))}</strong></div>
          <div style="display:flex;justify-content:space-between;gap:14px;"><span>Expenses:</span><strong class="num" style="color:#fb7185;">${esc(formatMoney(p.expenses_cents))}</strong></div>
          <div style="display:flex;justify-content:space-between;gap:14px;border-top:1px solid rgba(255,255,255,0.18);margin-top:4px;padding-top:4px;"><span>Net Cash Flow:</span><strong class="num">${esc(formatMoney(p.net_cents))}</strong></div>
        `;
        const rect = wrap.getBoundingClientRect();
        let left = e.clientX - rect.left + 14;
        if (left + 185 > rect.width) left = e.clientX - rect.left - 190;
        tip.style.left = `${Math.max(4, left)}px`;
        tip.style.top = `${Math.max(4, e.clientY - rect.top - 24)}px`;
        tip.style.opacity = '1';
      });
      col.addEventListener('mouseleave', () => {
        tip.style.opacity = '0';
      });
    });
  }

  function buildExpenseDonutHtml(categories, totalCents) {
    if (!categories || categories.length === 0 || totalCents <= 0) {
      return '<div class="empty-state"><p>No expenses recorded in this period.</p></div>';
    }
    const r = 64;
    const cx = 86;
    const cy = 86;
    const circumference = 2 * Math.PI * r;
    let offset = 0;

    const slices = categories.slice(0, 7).map((cat, idx) => {
      const frac = cat.amount_cents / totalCents;
      const len = frac * circumference;
      const color = CHART_COLORS[idx % CHART_COLORS.length];
      const svg = `<circle cx="${cx}" cy="${cy}" r="${r}" fill="none" stroke="${color}" stroke-width="20" stroke-dasharray="${len.toFixed(2)} ${(circumference - len).toFixed(2)}" stroke-dashoffset="${(-offset).toFixed(2)}" transform="rotate(-90 ${cx} ${cy})" />`;
      offset += len;
      return { svg, color, cat };
    });

    return `
      <div class="donut-layout">
        <svg viewBox="0 0 172 172" style="width:172px;height:172px;">
          <circle cx="${cx}" cy="${cy}" r="${r}" fill="none" stroke="var(--surface-hover)" stroke-width="20" />
          ${slices.map((s) => s.svg).join('')}
          <text x="${cx}" y="${cy - 4}" text-anchor="middle" font-size="11" fill="var(--text-muted)">Total Spend</text>
          <text x="${cx}" y="${cy + 15}" text-anchor="middle" font-size="15" font-weight="700" fill="var(--text)">${esc(formatMoney(totalCents, true))}</text>
        </svg>
        <div class="donut-list">
          ${slices.map(({ color, cat }) => `
            <div class="donut-row">
              <div class="donut-row-left">
                <span class="legend-dot" style="background:${color};margin:0;flex-shrink:0;"></span>
                <span class="donut-row-name">${esc(cat.category)}</span>
              </div>
              <div class="num" style="white-space:nowrap;">
                <strong>${esc(formatMoney(cat.amount_cents))}</strong>
                <span style="color:var(--text-muted);font-size:12px;"> (${cat.share_pct.toFixed(0)}%)</span>
              </div>
            </div>
          `).join('')}
        </div>
      </div>
    `;
  }

  function buildInvoicePipelineHtml(s) {
    const total = Math.max(1, s.paid_cents + s.sent_cents + s.overdue_cents + s.draft_cents);
    const pct = (v) => ((v / total) * 100).toFixed(2);
    return `
      <div class="pipeline-bar">
        ${s.paid_cents > 0 ? `<div style="width:${pct(s.paid_cents)}%;background:#10b981;" title="Paid"></div>` : ''}
        ${s.sent_cents > 0 ? `<div style="width:${pct(s.sent_cents)}%;background:#0ea5e9;" title="Sent"></div>` : ''}
        ${s.overdue_cents > 0 ? `<div style="width:${pct(s.overdue_cents)}%;background:#f43f5e;" title="Overdue"></div>` : ''}
        ${s.draft_cents > 0 ? `<div style="width:${pct(s.draft_cents)}%;background:#94a3b8;" title="Draft"></div>` : ''}
      </div>
      <div class="pipeline-stats">
        <div class="pipeline-stat">
          <div style="font-size:12px;color:var(--text-muted);">Paid (${s.paid_count})</div>
          <div class="num" style="font-size:16px;font-weight:700;color:var(--emerald);">${esc(formatMoney(s.paid_cents))}</div>
        </div>
        <div class="pipeline-stat">
          <div style="font-size:12px;color:var(--text-muted);">Sent / Open (${s.sent_count})</div>
          <div class="num" style="font-size:16px;font-weight:700;color:var(--sky);">${esc(formatMoney(s.sent_cents))}</div>
        </div>
        <div class="pipeline-stat">
          <div style="font-size:12px;color:var(--text-muted);">Overdue (${s.overdue_count})</div>
          <div class="num" style="font-size:16px;font-weight:700;color:var(--rose);">${esc(formatMoney(s.overdue_cents))}</div>
        </div>
        <div class="pipeline-stat">
          <div style="font-size:12px;color:var(--text-muted);">Drafts (${s.draft_count})</div>
          <div class="num" style="font-size:16px;font-weight:700;color:var(--text-muted);">${esc(formatMoney(s.draft_cents))}</div>
        </div>
      </div>
    `;
  }

  // --- View 2: Financial Statements & P&L ---

  function renderReportsView(root) {
    const d = state.dashboard;
    if (!d) return;
    const pnl = d.profit_and_loss;

    root.innerHTML = `
      <div class="toolbar no-print">
        <div class="segmented">
          ${periodBtn('this_month', 'This Month')}
          ${periodBtn('last_3_months', 'Last 3 Months')}
          ${periodBtn('last_6_months', 'Last 6 Months')}
          ${periodBtn('ytd', 'Year to Date')}
          ${periodBtn('all_time', 'All Time')}
        </div>
        <div class="filter-group">
          <a class="btn btn-secondary btn-sm" href="/api/transactions/export.csv?from=${encodeURIComponent(d.start_date)}&to=${encodeURIComponent(d.end_date)}">${ICONS.download} Export CSV</a>
          <button class="btn btn-primary btn-sm" id="print-pnl-btn">${ICONS.printer} Print / Save PDF</button>
        </div>
      </div>

      <section class="card">
        <div class="card-header">
          <div>
            <h2 class="card-title">Profit &amp; Loss Statement — ${esc(state.settings.company_name)}</h2>
            <p class="card-subtitle">Reporting Period: ${esc(d.start_date)} to ${esc(d.end_date)} · Currency: ${esc(state.settings.currency_code)}</p>
          </div>
          <span class="badge ${pnl.net_operating_income_cents >= 0 ? 'badge-emerald' : 'badge-rose'} num">
            Net Margin: ${pnl.profit_margin_pct.toFixed(1)}%
          </span>
        </div>
        <div class="card-body">
          <div class="grid-3" style="margin-bottom:20px;">
            <div class="pipeline-stat">
              <div style="font-size:12px;color:var(--text-muted);">Gross Revenue</div>
              <div class="num" style="font-size:20px;font-weight:700;color:var(--emerald);">${esc(formatMoney(pnl.gross_revenue_cents))}</div>
            </div>
            <div class="pipeline-stat">
              <div style="font-size:12px;color:var(--text-muted);">Operating Expenses</div>
              <div class="num" style="font-size:20px;font-weight:700;color:var(--rose);">${esc(formatMoney(pnl.total_expenses_cents))}</div>
            </div>
            <div class="pipeline-stat">
              <div style="font-size:12px;color:var(--text-muted);">Net Operating Income</div>
              <div class="num" style="font-size:20px;font-weight:700;color:${pnl.net_operating_income_cents >= 0 ? 'var(--emerald)' : 'var(--rose)'};">
                ${esc(formatMoney(pnl.net_operating_income_cents))}
              </div>
            </div>
          </div>

          <div class="grid-2">
            <div>
              <h3 style="margin:0 0 10px;font-size:14px;">Revenue Breakdown</h3>
              <table>
                <thead><tr><th>Category</th><th class="text-right">Entries</th><th class="text-right">Amount</th></tr></thead>
                <tbody>
                  ${pnl.revenue_lines.length === 0
                    ? '<tr><td colspan="3" style="color:var(--text-muted);">No revenue entries.</td></tr>'
                    : pnl.revenue_lines.map((r) => `
                      <tr>
                        <td>${esc(r.category)}</td>
                        <td class="text-right num">${r.count}</td>
                        <td class="text-right num" style="font-weight:600;">${esc(formatMoney(r.amount_cents))}</td>
                      </tr>
                    `).join('')}
                  <tr style="background:var(--surface-subtle);font-weight:700;">
                    <td>Total Revenue</td>
                    <td></td>
                    <td class="text-right num">${esc(formatMoney(pnl.gross_revenue_cents))}</td>
                  </tr>
                </tbody>
              </table>
            </div>

            <div>
              <h3 style="margin:0 0 10px;font-size:14px;">Expense Breakdown</h3>
              <table>
                <thead><tr><th>Category</th><th class="text-right">Share</th><th class="text-right">Amount</th></tr></thead>
                <tbody>
                  ${pnl.expense_lines.length === 0
                    ? '<tr><td colspan="3" style="color:var(--text-muted);">No expense entries.</td></tr>'
                    : pnl.expense_lines.map((r) => `
                      <tr>
                        <td>${esc(r.category)}</td>
                        <td class="text-right num">${r.share_pct.toFixed(1)}%</td>
                        <td class="text-right num" style="font-weight:600;">${esc(formatMoney(r.amount_cents))}</td>
                      </tr>
                    `).join('')}
                  <tr style="background:var(--surface-subtle);font-weight:700;">
                    <td>Total Operating Expenses</td>
                    <td></td>
                    <td class="text-right num">${esc(formatMoney(pnl.total_expenses_cents))}</td>
                  </tr>
                </tbody>
              </table>
            </div>
          </div>

          <div class="grid-2" style="margin-top:20px;">
            <div class="pipeline-stat">
              <div style="font-size:12px;color:var(--text-muted);">Tax Collected on Paid Invoices</div>
              <div class="num" style="font-size:17px;font-weight:700;">${esc(formatMoney(pnl.tax_collected_cents))}</div>
            </div>
            <div class="pipeline-stat">
              <div style="font-size:12px;color:var(--text-muted);">Tax-Deductible Business Expenses</div>
              <div class="num" style="font-size:17px;font-weight:700;">${esc(formatMoney(pnl.tax_deductible_expenses_cents))}</div>
            </div>
          </div>
        </div>
      </section>

      <section class="card">
        <div class="card-header">
          <div>
            <h2 class="card-title">Monthly Cash Flow Table</h2>
            <p class="card-subtitle">Month-by-month inflow, outflow, and net movement</p>
          </div>
        </div>
        <div class="table-wrap">
          <table>
            <thead>
              <tr>
                <th>Month</th>
                <th class="text-right">Revenue</th>
                <th class="text-right">Expenses</th>
                <th class="text-right">Net Cash Flow</th>
                <th class="text-right">Margin</th>
              </tr>
            </thead>
            <tbody>
              ${d.monthly_cash_flow.map((m) => {
                const margin = m.revenue_cents > 0 ? ((m.net_cents / m.revenue_cents) * 100).toFixed(1) + '%' : '—';
                return `
                  <tr>
                    <td><strong>${esc(m.label)}</strong></td>
                    <td class="text-right num" style="color:var(--emerald);">${esc(formatMoney(m.revenue_cents))}</td>
                    <td class="text-right num" style="color:var(--rose);">${esc(formatMoney(m.expenses_cents))}</td>
                    <td class="text-right num" style="font-weight:700;color:${m.net_cents >= 0 ? 'var(--emerald)' : 'var(--rose)'};">${esc(formatMoney(m.net_cents))}</td>
                    <td class="text-right num" style="color:var(--text-muted);">${margin}</td>
                  </tr>
                `;
              }).join('')}
            </tbody>
          </table>
        </div>
      </section>
    `;

    root.querySelectorAll('[data-period]').forEach((btn) => {
      btn.onclick = async () => {
        state.period = btn.dataset.period;
        await refreshCurrentRoute();
      };
    });
    document.getElementById('print-pnl-btn').onclick = () => window.print();
  }

  // --- View 3: Invoices ---

  function renderInvoicesView(root) {
    root.innerHTML = `
      <div class="toolbar">
        <div class="filter-group">
          <select class="select" id="inv-status-filter" style="width:auto;">
            <option value="all" ${state.filters.invoiceStatus === 'all' ? 'selected' : ''}>All Statuses</option>
            <option value="draft" ${state.filters.invoiceStatus === 'draft' ? 'selected' : ''}>Draft</option>
            <option value="sent" ${state.filters.invoiceStatus === 'sent' ? 'selected' : ''}>Sent</option>
            <option value="overdue" ${state.filters.invoiceStatus === 'overdue' ? 'selected' : ''}>Overdue</option>
            <option value="paid" ${state.filters.invoiceStatus === 'paid' ? 'selected' : ''}>Paid</option>
            <option value="cancelled" ${state.filters.invoiceStatus === 'cancelled' ? 'selected' : ''}>Cancelled</option>
          </select>
          <input class="input" id="inv-search" style="width:240px;" placeholder="Search invoice # or customer..." value="${esc(state.filters.invoiceQ)}" />
        </div>
        <button class="btn btn-primary" id="new-invoice-btn">${ICONS.plus} Create Invoice</button>
      </div>

      <div class="card">
        <div class="table-wrap">
          <table>
            <thead>
              <tr>
                <th>Invoice #</th>
                <th>Customer</th>
                <th>Issue / Due</th>
                <th>Status</th>
                <th class="text-right">Total</th>
                <th class="text-right">Actions</th>
              </tr>
            </thead>
            <tbody>
              ${state.invoices.length === 0
                ? '<tr><td colspan="6"><div class="empty-state"><h3>No invoices found</h3><p>Create your first invoice to start tracking revenue and receivables.</p></div></td></tr>'
                : state.invoices.map((inv) => `
                  <tr>
                    <td class="num" style="font-weight:700;">${esc(inv.invoice_number)}</td>
                    <td>${esc(inv.contact_name)}</td>
                    <td class="num">
                      <div>${esc(inv.issue_date)}</div>
                      <div style="font-size:12px;color:var(--text-muted);">Due ${esc(inv.due_date)}</div>
                    </td>
                    <td>${statusBadge(inv.status)}</td>
                    <td class="text-right num" style="font-weight:700;">${esc(formatMoney(inv.total_cents))}</td>
                    <td class="text-right">
                      <div style="display:inline-flex;gap:6px;flex-wrap:wrap;justify-content:flex-end;">
                        <button class="btn btn-secondary btn-sm" data-view-inv="${esc(inv.id)}">View / Print</button>
                        ${inv.status !== 'paid' && inv.status !== 'cancelled'
                          ? `<button class="btn btn-secondary btn-sm" data-stk-inv="${esc(inv.id)}">📲 STK / Pay</button>
                             <button class="btn btn-success btn-sm" data-pay-inv="${esc(inv.id)}">Mark Paid</button>`
                          : ''}
                        <button class="btn btn-ghost btn-sm" data-edit-inv="${esc(inv.id)}">Edit</button>
                        <button class="btn btn-danger btn-sm" data-del-inv="${esc(inv.id)}">Delete</button>
                      </div>
                    </td>
                  </tr>
                `).join('')}
            </tbody>
          </table>
        </div>
      </div>
    `;

    document.getElementById('new-invoice-btn').onclick = () => openInvoiceModal(null);
    document.getElementById('inv-status-filter').onchange = async (e) => {
      state.filters.invoiceStatus = e.target.value;
      await refreshCurrentRoute();
    };
    const searchEl = document.getElementById('inv-search');
    searchEl.onkeydown = async (e) => {
      if (e.key === 'Enter') {
        state.filters.invoiceQ = searchEl.value;
        await refreshCurrentRoute();
      }
    };
    searchEl.onblur = async () => {
      if (searchEl.value !== state.filters.invoiceQ) {
        state.filters.invoiceQ = searchEl.value;
        await refreshCurrentRoute();
      }
    };

    root.querySelectorAll('[data-view-inv]').forEach((b) => {
      b.onclick = () => {
        const inv = state.invoices.find((x) => x.id === b.dataset.viewInv);
        if (inv) openInvoicePrintModal(inv);
      };
    });
    root.querySelectorAll('[data-edit-inv]').forEach((b) => {
      b.onclick = () => {
        const inv = state.invoices.find((x) => x.id === b.dataset.editInv);
        if (inv) openInvoiceModal(inv);
      };
    });
    root.querySelectorAll('[data-stk-inv]').forEach((b) => {
      b.onclick = () => {
        const inv = state.invoices.find((x) => x.id === b.dataset.stkInv);
        if (inv && window.BizzyPayments) window.BizzyPayments.openCollectModal(moduleCtx(), { invoice: inv });
      };
    });
    root.querySelectorAll('[data-pay-inv]').forEach((b) => {
      b.onclick = async () => {
        try {
          await api(`/invoices/${b.dataset.payInv}/status`, {
            method: 'POST',
            body: JSON.stringify({ status: 'paid', paid_date: todayIso() }),
          });
          toast('Invoice marked paid & cash inflow recorded.', 'success');
          state.dashboard = null;
          await refreshCurrentRoute();
        } catch (err) {
          toast(err.message, 'error');
        }
      };
    });
    root.querySelectorAll('[data-del-inv]').forEach((b) => {
      b.onclick = async () => {
        if (!confirm('Delete this invoice permanently?')) return;
        try {
          await api(`/invoices/${b.dataset.delInv}`, { method: 'DELETE' });
          toast('Invoice deleted.');
          state.dashboard = null;
          await refreshCurrentRoute();
        } catch (err) {
          toast(err.message, 'error');
        }
      };
    });
  }

  function openInvoicePrintModal(inv) {
    if (window.BizzyDocStudio) {
      const contact = (state.contacts || []).find((c) => c.id === inv.contact_id);
      const enriched = {
        ...inv,
        contact_phone: inv.contact_phone || contact?.phone || '',
        contact_address: inv.contact_address || contact?.address || '',
      };
      window.BizzyDocStudio.openDocumentPrintModal('invoice', enriched, moduleCtx(), {
        title: `Invoice ${inv.invoice_number}`,
      });
      return;
    }
    const s = state.settings;
    openModal({
      title: `Invoice ${inv.invoice_number}`,
      large: true,
      bodyHtml: `
        <div class="invoice-sheet">
          <div class="invoice-sheet-header">
            <div class="invoice-brand-row">
              <img src="${esc(businessLogoSrc())}" alt="${esc(s.company_name)}" class="brand-logo ${hasCustomLogo() ? 'is-custom' : ''}" />
              <div>
                <h2 style="margin:0;font-size:22px;">${esc(s.company_name)}</h2>
                ${s.tagline ? `<div style="color:#64748b;font-size:13px;">${esc(s.tagline)}</div>` : ''}
                ${s.address ? `<div style="font-size:12.5px;margin-top:6px;color:#475569;">${esc(s.address)}</div>` : ''}
                <div style="font-size:12.5px;color:#475569;">${[s.email, s.phone, s.tax_id ? `Tax ID: ${s.tax_id}` : ''].filter(Boolean).map(esc).join(' · ')}</div>
              </div>
            </div>
            <div style="text-align:right;">
              <div style="font-size:24px;font-weight:800;letter-spacing:0.04em;color:#0284c7;">INVOICE</div>
              <div class="num" style="font-weight:700;margin-top:4px;">${esc(inv.invoice_number)}</div>
              <div style="margin-top:6px;">${statusBadge(inv.status)}</div>
            </div>
          </div>

          <div style="display:flex;justify-content:space-between;gap:20px;margin-bottom:24px;flex-wrap:wrap;">
            <div>
              <div style="font-size:11px;text-transform:uppercase;color:#64748b;font-weight:700;">Bill To</div>
              <div style="font-size:16px;font-weight:700;margin-top:2px;">${esc(inv.contact_name)}</div>
            </div>
            <div style="text-align:right;font-size:13px;" class="num">
              <div><strong>Issue Date:</strong> ${esc(inv.issue_date)}</div>
              <div><strong>Due Date:</strong> ${esc(inv.due_date)}</div>
              ${inv.paid_date ? `<div><strong>Paid Date:</strong> ${esc(inv.paid_date)}</div>` : ''}
            </div>
          </div>

          <table>
            <thead>
              <tr>
                <th>Description</th>
                <th class="text-right">Qty</th>
                <th class="text-right">Unit Price</th>
                <th class="text-right">Amount</th>
              </tr>
            </thead>
            <tbody>
              ${inv.items.map((item) => `
                <tr>
                  <td>${esc(item.description)}</td>
                  <td class="text-right num">${item.quantity}</td>
                  <td class="text-right num">${esc(formatMoney(item.unit_price_cents))}</td>
                  <td class="text-right num" style="font-weight:600;">${esc(formatMoney(item.line_total_cents))}</td>
                </tr>
              `).join('')}
            </tbody>
          </table>

          <div class="invoice-totals-box num">
            <div class="invoice-totals-row"><span>Subtotal</span><span>${esc(formatMoney(inv.subtotal_cents))}</span></div>
            ${inv.discount_cents > 0 ? `<div class="invoice-totals-row"><span>Discount</span><span>-${esc(formatMoney(inv.discount_cents))}</span></div>` : ''}
            <div class="invoice-totals-row"><span>Tax (${inv.tax_rate}%)</span><span>${esc(formatMoney(inv.tax_cents))}</span></div>
            <div class="invoice-totals-row grand"><span>Total Due</span><span>${esc(formatMoney(inv.total_cents))}</span></div>
          </div>

          ${inv.notes ? `<div style="margin-top:26px;padding-top:14px;border-top:1px solid #e2e8f0;font-size:13px;color:#475569;"><strong>Notes:</strong> ${esc(inv.notes)}</div>` : ''}
        </div>
      `,
      footerHtml: `
        <button class="btn btn-secondary" id="inv-print-close">Close</button>
        <button class="btn btn-primary" id="inv-print-go">${ICONS.printer} Print / Save PDF</button>
      `,
      onMount: () => {
        document.getElementById('inv-print-close').onclick = closeModal;
        document.getElementById('inv-print-go').onclick = () => window.print();
      },
    });
  }

  async function openInvoiceModal(inv) {
    const [contacts, products] = await Promise.all([api('/contacts'), api('/products')]);
    state.contacts = contacts;
    state.products = products;

    const customers = state.contacts.filter((c) => c.kind === 'customer' || c.kind === 'both');
    const items = inv?.items?.length
      ? inv.items.map((it) => ({
          product_id: it.product_id || '',
          description: it.description,
          quantity: it.quantity,
          unit_price: centsToInput(it.unit_price_cents),
        }))
      : [{ product_id: '', description: '', quantity: 1, unit_price: '0.00' }];

    openModal({
      title: inv ? `Edit Invoice ${inv.invoice_number}` : 'Create New Invoice',
      large: true,
      bodyHtml: `
        <form id="invoice-form" class="form-grid">
          <div class="form-field">
            <label>Customer</label>
            <select class="select" name="contact_id">
              <option value="">Walk-in / Custom Customer</option>
              ${customers.map((c) => `<option value="${esc(c.id)}" ${inv?.contact_id === c.id ? 'selected' : ''}>${esc(c.name)}</option>`).join('')}
            </select>
          </div>
          <div class="form-field">
            <label>Invoice Number (leave blank to auto-generate)</label>
            <input class="input" name="invoice_number" value="${esc(inv?.invoice_number || '')}" placeholder="e.g. ${esc(state.settings.invoice_prefix)}-2026-1015" />
          </div>
          <div class="form-field">
            <label>Issue Date</label>
            <input class="input" type="date" name="issue_date" required value="${esc(inv?.issue_date || todayIso())}" />
          </div>
          <div class="form-field">
            <label>Due Date</label>
            <input class="input" type="date" name="due_date" required value="${esc(inv?.due_date || addDaysIso(state.settings.payment_terms_days || 30))}" />
          </div>
          <div class="form-field">
            <label>Status</label>
            <select class="select" name="status">
              ${['draft', 'sent', 'paid', 'overdue', 'cancelled'].map((st) => `<option value="${st}" ${(inv?.status || state.settings.preferences?.numbering?.default_invoice_status || 'sent') === st ? 'selected' : ''}>${st[0].toUpperCase() + st.slice(1)}</option>`).join('')}
            </select>
          </div>
          <div class="form-field">
            <label>Tax Rate (%)</label>
            <input class="input" type="number" step="0.1" min="0" max="100" name="tax_rate" id="inv-tax-rate" value="${inv ? inv.tax_rate : state.settings.default_tax_rate}" />
          </div>

          <div class="form-field full">
            <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:4px;">
              <label style="margin:0;">Line Items</label>
              <button type="button" class="btn btn-secondary btn-sm" id="add-line-item-btn">${ICONS.plus} Add Line</button>
            </div>
            <div class="line-items-editor" id="line-items-container"></div>
          </div>

          <div class="form-field">
            <label>Discount (${esc(state.settings.currency_symbol)})</label>
            <input class="input" type="number" step="0.01" min="0" name="discount" id="inv-discount" value="${inv ? centsToInput(inv.discount_cents) : '0.00'}" />
          </div>
          <div class="form-field">
            <label>Computed Summary</label>
            <div class="pipeline-stat num" id="inv-live-summary" style="font-size:13px;"></div>
          </div>

          <div class="form-field full">
            <label>Notes / Payment Instructions</label>
            <textarea class="textarea" name="notes" placeholder="Thank you for your business!">${esc(inv ? (inv.notes || '') : (state.settings.preferences?.numbering?.default_invoice_notes || ''))}</textarea>
          </div>
        </form>
      `,
      footerHtml: `
        <button class="btn btn-secondary" type="button" id="inv-cancel-btn">Cancel</button>
        <button class="btn btn-primary" type="submit" form="invoice-form">${inv ? 'Save Changes' : 'Create Invoice'}</button>
      `,
      onMount: () => {
        document.getElementById('inv-cancel-btn').onclick = closeModal;
        const container = document.getElementById('line-items-container');
        const summaryEl = document.getElementById('inv-live-summary');
        const taxInput = document.getElementById('inv-tax-rate');
        const discInput = document.getElementById('inv-discount');

        function recalc() {
          let subtotal = 0;
          container.querySelectorAll('.line-item-row').forEach((row) => {
            const qty = parseFloat(row.querySelector('[data-qty]').value || '0') || 0;
            const unitCents = parseMoneyToCents(row.querySelector('[data-price]').value);
            const lineTotal = Math.round(qty * unitCents);
            subtotal += lineTotal;
            row.querySelector('[data-line-total]').textContent = formatMoney(lineTotal);
          });
          const discount = Math.min(subtotal, Math.max(0, parseMoneyToCents(discInput.value)));
          const taxRate = Math.max(0, parseFloat(taxInput.value || '0') || 0);
          const tax = Math.round((subtotal - discount) * (taxRate / 100));
          const total = subtotal - discount + tax;
          summaryEl.innerHTML = `Subtotal: <strong>${esc(formatMoney(subtotal))}</strong> · Tax: <strong>${esc(formatMoney(tax))}</strong> · Total: <strong style="color:var(--primary);">${esc(formatMoney(total))}</strong>`;
        }

        function addRow(item = { product_id: '', description: '', quantity: 1, unit_price: '0.00' }) {
          const row = document.createElement('div');
          row.className = 'line-item-row';
          row.innerHTML = `
            <select class="select" data-prod>
              <option value="">Custom item...</option>
              ${state.products.map((p) => `<option value="${esc(p.id)}" ${item.product_id === p.id ? 'selected' : ''}>${esc(p.name)}</option>`).join('')}
            </select>
            <input class="input" data-desc required placeholder="Description" value="${esc(item.description)}" />
            <input class="input num" data-qty type="number" step="0.01" min="0.01" value="${item.quantity}" />
            <input class="input num" data-price type="number" step="0.01" min="0" value="${esc(item.unit_price)}" />
            <div class="num text-right" data-line-total style="font-weight:600;font-size:13px;"></div>
            <button type="button" class="btn btn-ghost btn-icon" data-remove title="Remove line">✕</button>
          `;
          row.querySelector('[data-prod]').onchange = (e) => {
            const p = state.products.find((x) => x.id === e.target.value);
            if (p) {
              row.querySelector('[data-desc]').value = p.name;
              row.querySelector('[data-price]').value = centsToInput(p.unit_price_cents);
              recalc();
            }
          };
          row.querySelector('[data-qty]').oninput = recalc;
          row.querySelector('[data-price]').oninput = recalc;
          row.querySelector('[data-remove]').onclick = () => {
            if (container.querySelectorAll('.line-item-row').length > 1) {
              row.remove();
              recalc();
            }
          };
          container.appendChild(row);
          recalc();
        }

        items.forEach(addRow);
        document.getElementById('add-line-item-btn').onclick = () => addRow();
        taxInput.oninput = recalc;
        discInput.oninput = recalc;

        document.getElementById('invoice-form').onsubmit = async (e) => {
          e.preventDefault();
          const fd = new FormData(e.target);
          const lineItems = [];
          container.querySelectorAll('.line-item-row').forEach((row) => {
            lineItems.push({
              product_id: row.querySelector('[data-prod]').value || null,
              description: row.querySelector('[data-desc]').value,
              quantity: parseFloat(row.querySelector('[data-qty]').value || '1'),
              unit_price_cents: parseMoneyToCents(row.querySelector('[data-price]').value),
            });
          });
          const payload = {
            invoice_number: fd.get('invoice_number') || null,
            contact_id: fd.get('contact_id') || null,
            status: fd.get('status'),
            issue_date: fd.get('issue_date'),
            due_date: fd.get('due_date'),
            discount_cents: parseMoneyToCents(fd.get('discount')),
            tax_rate: parseFloat(fd.get('tax_rate') || '0') || 0,
            notes: fd.get('notes'),
            items: lineItems,
          };
          try {
            if (inv) {
              await api(`/invoices/${inv.id}`, { method: 'PUT', body: JSON.stringify(payload) });
              toast('Invoice updated.', 'success');
            } else {
              await api('/invoices', { method: 'POST', body: JSON.stringify(payload) });
              toast('Invoice created.', 'success');
            }
            closeModal();
            state.dashboard = null;
            await refreshCurrentRoute();
          } catch (err) {
            toast(err.message, 'error');
          }
        };
      },
    });
  }

  // --- View 4: Transactions & Expenses Ledger ---

  function renderTransactionsView(root) {
    const totalIn = state.transactions.filter((t) => t.kind === 'income').reduce((a, b) => a + b.amount_cents, 0);
    const totalOut = state.transactions.filter((t) => t.kind === 'expense').reduce((a, b) => a + b.amount_cents, 0);
    const net = totalIn - totalOut;

    const exportQs = new URLSearchParams();
    if (state.filters.txKind !== 'all') exportQs.set('kind', state.filters.txKind);
    if (state.filters.txQ.trim()) exportQs.set('q', state.filters.txQ.trim());

    root.innerHTML = `
      <div class="grid-3">
        <div class="kpi-card">
          <span class="kpi-label">Filtered Inflows</span>
          <div class="kpi-value num" style="color:var(--emerald);">${esc(formatMoney(totalIn))}</div>
        </div>
        <div class="kpi-card">
          <span class="kpi-label">Filtered Expenses</span>
          <div class="kpi-value num" style="color:var(--rose);">${esc(formatMoney(totalOut))}</div>
        </div>
        <div class="kpi-card">
          <span class="kpi-label">Net Cash Flow</span>
          <div class="kpi-value num" style="color:${net >= 0 ? 'var(--emerald)' : 'var(--rose)'};">${esc(formatMoney(net))}</div>
        </div>
      </div>

      <div class="toolbar">
        <div class="filter-group">
          <select class="select" id="tx-kind-filter" style="width:auto;">
            <option value="all" ${state.filters.txKind === 'all' ? 'selected' : ''}>All Types</option>
            <option value="expense" ${state.filters.txKind === 'expense' ? 'selected' : ''}>Expenses Only</option>
            <option value="income" ${state.filters.txKind === 'income' ? 'selected' : ''}>Income Only</option>
          </select>
          <select class="select" id="tx-account-filter" style="width:auto;">
            <option value="all" ${state.filters.txAccount === 'all' ? 'selected' : ''}>All Accounts</option>
            <option value="Cash" ${state.filters.txAccount === 'Cash' ? 'selected' : ''}>Cash</option>
            <option value="Mpesa" ${state.filters.txAccount === 'Mpesa' ? 'selected' : ''}>M-Pesa</option>
            <option value="Bank" ${state.filters.txAccount === 'Bank' ? 'selected' : ''}>Bank</option>
          </select>
          <input class="input" id="tx-search" style="width:220px;" placeholder="Search desc, M-Pesa code, ref..." value="${esc(state.filters.txQ)}" />
        </div>
        <div class="filter-group">
          <button class="btn btn-secondary btn-sm" id="ledger-collect-btn">📲 Collect / STK</button>
          <button class="btn btn-secondary btn-sm" id="ledger-move-money">⇄ Move Money</button>
          <a class="btn btn-secondary btn-sm" href="/api/transactions/export.csv?${exportQs.toString()}">${ICONS.download} Export CSV</a>
          <button class="btn btn-secondary btn-sm" id="add-income-btn">${ICONS.plus} Record Income</button>
          <button class="btn btn-primary btn-sm" id="add-expense-btn">${ICONS.plus} Record Expense</button>
        </div>
      </div>

      <div class="card">
        <div class="table-wrap">
          <table>
            <thead>
              <tr>
                <th>Date</th>
                <th>Description</th>
                <th>Category &amp; Module</th>
                <th>Account / Ref</th>
                <th class="text-right">Amount</th>
                <th class="text-right">Actions</th>
              </tr>
            </thead>
            <tbody>
              ${state.transactions.length === 0
                ? '<tr><td colspan="6"><div class="empty-state"><h3>No transactions found</h3><p>Record an expense or mark an invoice paid to populate your ledger.</p></div></td></tr>'
                : state.transactions.map((tx) => `
                  <tr>
                    <td class="num">${esc(tx.tx_date)}</td>
                    <td>
                      <div style="font-weight:600;">${esc(tx.description)}</div>
                      <div style="font-size:12px;color:var(--text-muted);">
                        ${tx.contact_name ? esc(tx.contact_name) : ''}
                        ${tx.tax_deductible ? '<span class="badge badge-sky" style="margin-left:4px;">Tax Deductible</span>' : ''}
                        ${tx.invoice_id ? '<span class="badge badge-primary" style="margin-left:4px;">Invoice Linked</span>' : ''}
                      </div>
                    </td>
                    <td>
                      <span class="badge badge-muted">${esc(tx.category)}</span>
                      ${tx.module && tx.module !== 'general' ? `<span class="badge badge-primary" style="margin-left:4px;">${esc(tx.module.replace('_', ' '))}</span>` : ''}
                    </td>
                    <td style="font-size:12.5px;color:var(--text-muted);">
                      <div><strong>${tx.account === 'Mpesa' ? 'M-Pesa' : esc(tx.account || 'Cash')}</strong>${tx.mpesa_code ? ` · <span class="num">${esc(tx.mpesa_code)}</span>` : ''}</div>
                      ${tx.reference ? `<div class="num">${esc(tx.reference)}</div>` : ''}
                    </td>
                    <td class="text-right num" style="font-weight:700;color:${tx.kind === 'income' ? 'var(--emerald)' : 'var(--rose)'};">
                      ${tx.kind === 'income' ? '+' : '-'}${esc(formatMoney(tx.amount_cents))}
                    </td>
                    <td class="text-right">
                      ${tx.invoice_id
                        ? '<span style="font-size:12px;color:var(--text-soft);">Managed by invoice</span>'
                        : `<div style="display:inline-flex;gap:6px;">
                            <button class="btn btn-ghost btn-sm" data-edit-tx="${esc(tx.id)}">Edit</button>
                            <button class="btn btn-danger btn-sm" data-del-tx="${esc(tx.id)}">Delete</button>
                          </div>`}
                    </td>
                  </tr>
                `).join('')}
            </tbody>
          </table>
        </div>
      </div>
    `;

    document.getElementById('ledger-collect-btn').onclick = () => window.BizzyPayments?.openCollectModal(moduleCtx());
    document.getElementById('ledger-move-money').onclick = () => window.BizzyModules.openMoveMoneyModal(moduleCtx());
    document.getElementById('add-expense-btn').onclick = () => openTransactionModal(null, 'expense');
    document.getElementById('add-income-btn').onclick = () => openTransactionModal(null, 'income');
    document.getElementById('tx-kind-filter').onchange = async (e) => {
      state.filters.txKind = e.target.value;
      await refreshCurrentRoute();
    };
    document.getElementById('tx-account-filter').onchange = async (e) => {
      state.filters.txAccount = e.target.value;
      await refreshCurrentRoute();
    };
    const searchEl = document.getElementById('tx-search');
    searchEl.onkeydown = async (e) => {
      if (e.key === 'Enter') {
        state.filters.txQ = searchEl.value;
        await refreshCurrentRoute();
      }
    };
    searchEl.onblur = async () => {
      if (searchEl.value !== state.filters.txQ) {
        state.filters.txQ = searchEl.value;
        await refreshCurrentRoute();
      }
    };

    root.querySelectorAll('[data-edit-tx]').forEach((b) => {
      b.onclick = () => {
        const tx = state.transactions.find((x) => x.id === b.dataset.editTx);
        if (tx) openTransactionModal(tx, tx.kind);
      };
    });
    root.querySelectorAll('[data-del-tx]').forEach((b) => {
      b.onclick = async () => {
        if (!confirm('Delete this transaction?')) return;
        try {
          await api(`/transactions/${b.dataset.delTx}`, { method: 'DELETE' });
          toast('Transaction deleted.');
          state.dashboard = null;
          await refreshCurrentRoute();
        } catch (err) {
          toast(err.message, 'error');
        }
      };
    });
  }

  async function openTransactionModal(tx, defaultKind = 'expense') {
    const [contacts, cats] = await Promise.all([
      api('/contacts'),
      api('/transactions/categories'),
    ]);
    state.contacts = contacts;
    state.categories = cats;
    const kind = tx?.kind || defaultKind;
    const activeCats = kind === 'income' ? (cats.income || []) : (cats.expense || []);

    openModal({
      title: tx ? 'Edit Transaction' : kind === 'income' ? 'Record Income' : 'Record Expense',
      bodyHtml: `
        <form id="tx-form" class="form-grid">
          <div class="form-field">
            <label>Type</label>
            <select class="select" name="kind" id="tx-kind-select">
              <option value="expense" ${kind === 'expense' ? 'selected' : ''}>Expense (Outflow)</option>
              <option value="income" ${kind === 'income' ? 'selected' : ''}>Income (Inflow)</option>
            </select>
          </div>
          <div class="form-field">
            <label>Date</label>
            <input class="input" type="date" name="tx_date" required value="${esc(tx?.tx_date || todayIso())}" />
          </div>
          <div class="form-field">
            <label>Category</label>
            <input class="input" list="tx-cat-datalist" name="category" required value="${esc(tx?.category || '')}" placeholder="Type or pick a category..." />
            <datalist id="tx-cat-datalist">
              ${activeCats.map((c) => `<option value="${esc(c)}"></option>`).join('')}
            </datalist>
          </div>
          <div class="form-field">
            <label>Amount (${esc(state.settings.currency_symbol)})</label>
            <input class="input num" type="number" step="0.01" min="0.01" name="amount" required value="${tx ? centsToInput(tx.amount_cents) : ''}" placeholder="0.00" />
          </div>
          <div class="form-field full">
            <label>Description</label>
            <input class="input" name="description" required value="${esc(tx?.description || '')}" placeholder="Describe this transaction" />
          </div>
          <div class="form-field">
            <label>Money Account</label>
            <select class="select" name="account">
              <option value="Cash" ${(tx?.account || 'Cash') === 'Cash' ? 'selected' : ''}>Cash</option>
              <option value="Mpesa" ${tx?.account === 'Mpesa' ? 'selected' : ''}>M-Pesa</option>
              <option value="Bank" ${tx?.account === 'Bank' ? 'selected' : ''}>Bank</option>
            </select>
          </div>
          <div class="form-field">
            <label>M-Pesa Confirmation Code (optional)</label>
            <input class="input" name="mpesa_code" value="${esc(tx?.mpesa_code || '')}" placeholder="Optional M-Pesa ref" />
          </div>
          <div class="form-field">
            <label>Industry Module</label>
            <select class="select" name="module">
              <option value="general" ${(tx?.module || 'general') === 'general' ? 'selected' : ''}>General / Shared</option>
              ${(state.settings.enabled_modules || []).map((m) => `<option value="${esc(m)}" ${tx?.module === m ? 'selected' : ''}>${esc(window.BizzyModules.getMeta(m).shortName)}</option>`).join('')}
            </select>
          </div>
          <div class="form-field">
            <label>Vendor / Contact (optional)</label>
            <select class="select" name="contact_id">
              <option value="">None</option>
              ${state.contacts.map((c) => `<option value="${esc(c.id)}" ${tx?.contact_id === c.id ? 'selected' : ''}>${esc(c.name)}</option>`).join('')}
            </select>
          </div>
          <div class="form-field">
            <label>Reference / Receipt #</label>
            <input class="input" name="reference" value="${esc(tx?.reference || '')}" placeholder="Optional reference" />
          </div>
          <div class="form-field" style="justify-content:end;">
            <label class="checkbox-row">
              <input type="checkbox" name="tax_deductible" ${(tx ? tx.tax_deductible : kind === 'expense') ? 'checked' : ''} />
              <span>Tax-deductible expense</span>
            </label>
          </div>
          <div class="form-field full">
            <label>Notes</label>
            <textarea class="textarea" name="notes">${esc(tx?.notes || '')}</textarea>
          </div>
        </form>
      `,
      footerHtml: `
        <button class="btn btn-secondary" type="button" id="tx-cancel-btn">Cancel</button>
        <button class="btn btn-primary" type="submit" form="tx-form">${tx ? 'Save Changes' : 'Save Entry'}</button>
      `,
      onMount: () => {
        document.getElementById('tx-cancel-btn').onclick = closeModal;
        const kindSel = document.getElementById('tx-kind-select');
        const dl = document.getElementById('tx-cat-datalist');
        kindSel.onchange = () => {
          const list = kindSel.value === 'income' ? (cats.income || []) : (cats.expense || []);
          dl.innerHTML = list.map((c) => `<option value="${esc(c)}"></option>`).join('');
        };
        document.getElementById('tx-form').onsubmit = async (e) => {
          e.preventDefault();
          const fd = new FormData(e.target);
          const payload = {
            kind: fd.get('kind'),
            tx_date: fd.get('tx_date'),
            category: fd.get('category'),
            amount_cents: parseMoneyToCents(fd.get('amount')),
            description: fd.get('description'),
            account: fd.get('account'),
            module: fd.get('module'),
            mpesa_code: fd.get('mpesa_code'),
            contact_id: fd.get('contact_id') || null,
            reference: fd.get('reference'),
            tax_deductible: fd.get('tax_deductible') === 'on',
            notes: fd.get('notes'),
          };
          try {
            if (tx) {
              await api(`/transactions/${tx.id}`, { method: 'PUT', body: JSON.stringify(payload) });
              toast('Transaction updated.', 'success');
            } else {
              await api('/transactions', { method: 'POST', body: JSON.stringify(payload) });
              toast('Transaction recorded.', 'success');
            }
            closeModal();
            state.dashboard = null;
            await refreshCurrentRoute();
          } catch (err) {
            toast(err.message, 'error');
          }
        };
      },
    });
  }

  // --- View 5: Contacts (CRM) ---

  function renderContactsView(root) {
    root.innerHTML = `
      <div class="toolbar">
        <div class="filter-group">
          <select class="select" id="contact-kind-filter" style="width:auto;">
            <option value="all" ${state.filters.contactKind === 'all' ? 'selected' : ''}>All Contacts</option>
            <option value="customer" ${state.filters.contactKind === 'customer' ? 'selected' : ''}>Customers</option>
            <option value="supplier" ${state.filters.contactKind === 'supplier' ? 'selected' : ''}>Suppliers</option>
          </select>
          <input class="input" id="contact-search" style="width:240px;" placeholder="Search name, contact, email..." value="${esc(state.filters.contactQ)}" />
        </div>
        <button class="btn btn-primary" id="new-contact-btn">${ICONS.plus} Add Contact</button>
      </div>

      <div class="card">
        <div class="table-wrap">
          <table>
            <thead>
              <tr>
                <th>Company / Name</th>
                <th>Type</th>
                <th>Contact Details</th>
                <th>Status</th>
                <th class="text-right">Total Billed</th>
                <th class="text-right">Outstanding</th>
                <th class="text-right">Actions</th>
              </tr>
            </thead>
            <tbody>
              ${state.contacts.length === 0
                ? '<tr><td colspan="7"><div class="empty-state"><h3>No contacts yet</h3><p>Add customers and suppliers to link invoices and expenses.</p></div></td></tr>'
                : state.contacts.map((c) => `
                  <tr>
                    <td>
                      <div style="font-weight:700;">${esc(c.name)}</div>
                      ${c.contact_person ? `<div style="font-size:12px;color:var(--text-muted);">${esc(c.contact_person)}</div>` : ''}
                    </td>
                    <td><span class="badge ${c.kind === 'supplier' ? 'badge-amber' : 'badge-primary'}">${esc(c.kind)}</span></td>
                    <td style="font-size:12.5px;">
                      <div>${esc(c.email || '—')}</div>
                      <div style="color:var(--text-muted);">${esc(c.phone || '')}</div>
                    </td>
                    <td><span class="badge ${c.status === 'active' ? 'badge-emerald' : c.status === 'lead' ? 'badge-sky' : 'badge-muted'}">${esc(c.status)}</span></td>
                    <td class="text-right num">${esc(formatMoney(c.total_invoiced_cents))}</td>
                    <td class="text-right num" style="font-weight:600;color:${c.outstanding_cents > 0 ? 'var(--amber)' : 'var(--text-muted)'};">${esc(formatMoney(c.outstanding_cents))}</td>
                    <td class="text-right">
                      <div style="display:inline-flex;gap:6px;">
                        ${c.kind !== 'supplier' ? `<button class="btn btn-secondary btn-sm" data-charge-contact="${esc(c.id)}">📲 Collect</button>` : ''}
                        <button class="btn btn-ghost btn-sm" data-edit-contact="${esc(c.id)}">Edit</button>
                        <button class="btn btn-danger btn-sm" data-del-contact="${esc(c.id)}">Delete</button>
                      </div>
                    </td>
                  </tr>
                `).join('')}
            </tbody>
          </table>
        </div>
      </div>
    `;

    document.getElementById('new-contact-btn').onclick = () => openContactModal(null);
    document.getElementById('contact-kind-filter').onchange = async (e) => {
      state.filters.contactKind = e.target.value;
      await refreshCurrentRoute();
    };
    const searchEl = document.getElementById('contact-search');
    searchEl.onkeydown = async (e) => {
      if (e.key === 'Enter') {
        state.filters.contactQ = searchEl.value;
        await refreshCurrentRoute();
      }
    };
    searchEl.onblur = async () => {
      if (searchEl.value !== state.filters.contactQ) {
        state.filters.contactQ = searchEl.value;
        await refreshCurrentRoute();
      }
    };
    root.querySelectorAll('[data-charge-contact]').forEach((b) => {
      b.onclick = () => {
        const c = state.contacts.find((x) => x.id === b.dataset.chargeContact);
        if (c && window.BizzyPayments) window.BizzyPayments.openCollectModal(moduleCtx(), { contact: c });
      };
    });
    root.querySelectorAll('[data-edit-contact]').forEach((b) => {
      b.onclick = () => {
        const c = state.contacts.find((x) => x.id === b.dataset.editContact);
        if (c) openContactModal(c);
      };
    });
    root.querySelectorAll('[data-del-contact]').forEach((b) => {
      b.onclick = async () => {
        if (!confirm('Delete this contact? Existing invoices will retain their historical name snapshot.')) return;
        try {
          await api(`/contacts/${b.dataset.delContact}`, { method: 'DELETE' });
          toast('Contact deleted.');
          await refreshCurrentRoute();
        } catch (err) {
          toast(err.message, 'error');
        }
      };
    });
  }

  function openContactModal(c) {
    openModal({
      title: c ? `Edit ${c.name}` : 'Add Contact',
      bodyHtml: `
        <form id="contact-form" class="form-grid">
          <div class="form-field full">
            <label>Company or Full Name</label>
            <input class="input" name="name" required value="${esc(c?.name || '')}" placeholder="Acme Corp." />
          </div>
          <div class="form-field">
            <label>Contact Type</label>
            <select class="select" name="kind">
              <option value="customer" ${(c?.kind || 'customer') === 'customer' ? 'selected' : ''}>Customer</option>
              <option value="supplier" ${c?.kind === 'supplier' ? 'selected' : ''}>Supplier / Vendor</option>
              <option value="both" ${c?.kind === 'both' ? 'selected' : ''}>Both</option>
            </select>
          </div>
          <div class="form-field">
            <label>Status</label>
            <select class="select" name="status">
              <option value="active" ${(c?.status || 'active') === 'active' ? 'selected' : ''}>Active</option>
              <option value="lead" ${c?.status === 'lead' ? 'selected' : ''}>Lead</option>
              <option value="inactive" ${c?.status === 'inactive' ? 'selected' : ''}>Inactive</option>
            </select>
          </div>
          <div class="form-field">
            <label>Primary Contact Person</label>
            <input class="input" name="contact_person" value="${esc(c?.contact_person || '')}" />
          </div>
          <div class="form-field">
            <label>Tax / VAT ID</label>
            <input class="input" name="tax_id" value="${esc(c?.tax_id || '')}" />
          </div>
          <div class="form-field">
            <label>Email</label>
            <input class="input" type="email" name="email" value="${esc(c?.email || '')}" />
          </div>
          <div class="form-field">
            <label>Phone</label>
            <input class="input" name="phone" value="${esc(c?.phone || '')}" />
          </div>
          <div class="form-field full">
            <label>Address</label>
            <input class="input" name="address" value="${esc(c?.address || '')}" />
          </div>
          <div class="form-field full">
            <label>Notes</label>
            <textarea class="textarea" name="notes">${esc(c?.notes || '')}</textarea>
          </div>
        </form>
      `,
      footerHtml: `
        <button class="btn btn-secondary" type="button" id="contact-cancel-btn">Cancel</button>
        <button class="btn btn-primary" type="submit" form="contact-form">${c ? 'Save Changes' : 'Create Contact'}</button>
      `,
      onMount: () => {
        document.getElementById('contact-cancel-btn').onclick = closeModal;
        document.getElementById('contact-form').onsubmit = async (e) => {
          e.preventDefault();
          const fd = new FormData(e.target);
          const payload = Object.fromEntries(fd.entries());
          try {
            if (c) {
              await api(`/contacts/${c.id}`, { method: 'PUT', body: JSON.stringify(payload) });
              toast('Contact updated.', 'success');
            } else {
              await api('/contacts', { method: 'POST', body: JSON.stringify(payload) });
              toast('Contact created.', 'success');
            }
            closeModal();
            await refreshCurrentRoute();
          } catch (err) {
            toast(err.message, 'error');
          }
        };
      },
    });
  }

  // --- View 6: Products & Inventory ---

  function renderProductsView(root) {
    root.innerHTML = `
      <div class="toolbar">
        <div class="filter-group">
          <select class="select" id="prod-kind-filter" style="width:auto;">
            <option value="all" ${state.filters.productKind === 'all' ? 'selected' : ''}>Products &amp; Services</option>
            <option value="product" ${state.filters.productKind === 'product' ? 'selected' : ''}>Physical Products</option>
            <option value="service" ${state.filters.productKind === 'service' ? 'selected' : ''}>Services</option>
          </select>
          <label class="checkbox-row" style="padding:6px 10px;">
            <input type="checkbox" id="prod-low-only" ${state.filters.productLowOnly ? 'checked' : ''} />
            <span>Low stock only</span>
          </label>
          <input class="input" id="prod-search" style="width:220px;" placeholder="Search SKU or name..." value="${esc(state.filters.productQ)}" />
        </div>
        <button class="btn btn-primary" id="new-product-btn">${ICONS.plus} Add Item</button>
      </div>

      <div class="card">
        <div class="table-wrap">
          <table>
            <thead>
              <tr>
                <th>SKU / Item</th>
                <th>Category</th>
                <th class="text-right">Cost</th>
                <th class="text-right">Price</th>
                <th class="text-right">Margin</th>
                <th class="text-right">Stock</th>
                <th class="text-right">Actions</th>
              </tr>
            </thead>
            <tbody>
              ${state.products.length === 0
                ? '<tr><td colspan="7"><div class="empty-state"><h3>No catalog items found</h3><p>Add products or services to speed up invoicing and track inventory levels.</p></div></td></tr>'
                : state.products.map((p) => {
                  const margin = p.unit_price_cents > 0
                    ? (((p.unit_price_cents - p.unit_cost_cents) / p.unit_price_cents) * 100).toFixed(0) + '%'
                    : '—';
                  return `
                    <tr>
                      <td>
                        <div style="font-weight:700;">${esc(p.name)}</div>
                        <div style="font-size:12px;color:var(--text-muted);" class="num">${esc(p.sku)} · <span style="text-transform:capitalize;">${esc(p.kind)}</span></div>
                      </td>
                      <td><span class="badge badge-muted">${esc(p.category)}</span></td>
                      <td class="text-right num" style="color:var(--text-muted);">${esc(formatMoney(p.unit_cost_cents))}</td>
                      <td class="text-right num" style="font-weight:700;">${esc(formatMoney(p.unit_price_cents))}</td>
                      <td class="text-right num">${margin}</td>
                      <td class="text-right num">
                        ${p.kind === 'service'
                          ? '<span class="badge badge-sky">Service</span>'
                          : `<div style="display:inline-flex;align-items:center;gap:6px;">
                              <button class="btn btn-secondary btn-sm" data-adj="${esc(p.id)}" data-delta="-1">−</button>
                              <span class="badge ${p.is_low_stock ? 'badge-amber' : 'badge-emerald'}">${p.stock_qty}</span>
                              <button class="btn btn-secondary btn-sm" data-adj="${esc(p.id)}" data-delta="1">+</button>
                            </div>`}
                      </td>
                      <td class="text-right">
                        <div style="display:inline-flex;gap:6px;">
                          <button class="btn btn-ghost btn-sm" data-edit-prod="${esc(p.id)}">Edit</button>
                          <button class="btn btn-danger btn-sm" data-del-prod="${esc(p.id)}">Delete</button>
                        </div>
                      </td>
                    </tr>
                  `;
                }).join('')}
            </tbody>
          </table>
        </div>
      </div>
    `;

    document.getElementById('new-product-btn').onclick = () => openProductModal(null);
    document.getElementById('prod-kind-filter').onchange = async (e) => {
      state.filters.productKind = e.target.value;
      await refreshCurrentRoute();
    };
    document.getElementById('prod-low-only').onchange = async (e) => {
      state.filters.productLowOnly = e.target.checked;
      await refreshCurrentRoute();
    };
    const searchEl = document.getElementById('prod-search');
    searchEl.onkeydown = async (e) => {
      if (e.key === 'Enter') {
        state.filters.productQ = searchEl.value;
        await refreshCurrentRoute();
      }
    };
    searchEl.onblur = async () => {
      if (searchEl.value !== state.filters.productQ) {
        state.filters.productQ = searchEl.value;
        await refreshCurrentRoute();
      }
    };

    root.querySelectorAll('[data-adj]').forEach((b) => {
      b.onclick = async () => {
        try {
          await api(`/products/${b.dataset.adj}/adjust-stock`, {
            method: 'POST',
            body: JSON.stringify({ delta: Number(b.dataset.delta) }),
          });
          state.dashboard = null;
          await refreshCurrentRoute();
        } catch (err) {
          toast(err.message, 'error');
        }
      };
    });
    root.querySelectorAll('[data-edit-prod]').forEach((b) => {
      b.onclick = () => {
        const p = state.products.find((x) => x.id === b.dataset.editProd);
        if (p) openProductModal(p);
      };
    });
    root.querySelectorAll('[data-del-prod]').forEach((b) => {
      b.onclick = async () => {
        if (!confirm('Delete this catalog item?')) return;
        try {
          await api(`/products/${b.dataset.delProd}`, { method: 'DELETE' });
          toast('Item deleted.');
          state.dashboard = null;
          await refreshCurrentRoute();
        } catch (err) {
          toast(err.message, 'error');
        }
      };
    });
  }

  function openProductModal(p, defaultKind = 'product') {
    const kind = p?.kind || defaultKind;
    openModal({
      title: p ? `Edit ${p.name}` : kind === 'service' ? 'Add Service' : 'Add Product or Service',
      bodyHtml: `
        <form id="prod-form" class="form-grid">
          <div class="form-field">
            <label>SKU / Code</label>
            <input class="input" name="sku" required value="${esc(p?.sku || '')}" placeholder="Unique code" />
          </div>
          <div class="form-field">
            <label>Type</label>
            <select class="select" name="kind">
              <option value="product" ${kind === 'product' ? 'selected' : ''}>Physical Product (Tracks Stock)</option>
              <option value="service" ${kind === 'service' ? 'selected' : ''}>Service</option>
            </select>
          </div>
          <div class="form-field full">
            <label>Name</label>
            <input class="input" name="name" required value="${esc(p?.name || '')}" />
          </div>
          <div class="form-field">
            <label>Category</label>
            <input class="input" name="category" value="${esc(p?.category || 'General')}" />
          </div>
          <div class="form-field">
            <label>Unit Cost (${esc(state.settings.currency_symbol)})</label>
            <input class="input num" type="number" step="0.01" min="0" name="unit_cost" value="${p ? centsToInput(p.unit_cost_cents) : '0.00'}" />
          </div>
          <div class="form-field">
            <label>Sale Price (${esc(state.settings.currency_symbol)})</label>
            <input class="input num" type="number" step="0.01" min="0" name="unit_price" required value="${p ? centsToInput(p.unit_price_cents) : '0.00'}" />
          </div>
          <div class="form-field">
            <label>Stock Quantity</label>
            <input class="input num" type="number" min="0" name="stock_qty" value="${p ? p.stock_qty : 0}" />
          </div>
          <div class="form-field">
            <label>Low-Stock Alert Threshold</label>
            <input class="input num" type="number" min="0" name="reorder_level" value="${p ? p.reorder_level : 5}" />
          </div>
          <div class="form-field full">
            <label>Description</label>
            <textarea class="textarea" name="description">${esc(p?.description || '')}</textarea>
          </div>
        </form>
      `,
      footerHtml: `
        <button class="btn btn-secondary" type="button" id="prod-cancel-btn">Cancel</button>
        <button class="btn btn-primary" type="submit" form="prod-form">${p ? 'Save Changes' : 'Create Item'}</button>
      `,
      onMount: () => {
        document.getElementById('prod-cancel-btn').onclick = closeModal;
        document.getElementById('prod-form').onsubmit = async (e) => {
          e.preventDefault();
          const fd = new FormData(e.target);
          const payload = {
            sku: fd.get('sku'),
            kind: fd.get('kind'),
            name: fd.get('name'),
            category: fd.get('category'),
            unit_cost_cents: parseMoneyToCents(fd.get('unit_cost')),
            unit_price_cents: parseMoneyToCents(fd.get('unit_price')),
            stock_qty: parseInt(fd.get('stock_qty') || '0', 10) || 0,
            reorder_level: parseInt(fd.get('reorder_level') || '5', 10) || 0,
            description: fd.get('description'),
            active: true,
          };
          try {
            if (p) {
              await api(`/products/${p.id}`, { method: 'PUT', body: JSON.stringify(payload) });
              toast('Item updated.', 'success');
            } else {
              await api('/products', { method: 'POST', body: JSON.stringify(payload) });
              toast('Item added to catalog.', 'success');
            }
            closeModal();
            state.dashboard = null;
            await refreshCurrentRoute();
          } catch (err) {
            toast(err.message, 'error');
          }
        };
      },
    });
  }

  // --- View 7: Tasks ---

  function renderTasksView(root) {
    const cols = [
      { key: 'todo', label: 'To Do', next: 'in_progress', nextLabel: 'Start →' },
      { key: 'in_progress', label: 'In Progress', next: 'done', nextLabel: 'Complete ✓' },
      { key: 'done', label: 'Completed', next: 'todo', nextLabel: 'Reopen' },
    ];

    root.innerHTML = `
      <div class="toolbar">
        <div style="color:var(--text-muted);font-size:13px;">
          ${state.tasks.filter((t) => t.status !== 'done').length} open · ${state.tasks.filter((t) => t.status === 'done').length} completed
        </div>
        <button class="btn btn-primary" id="new-task-btn">${ICONS.plus} Add Task</button>
      </div>

      <div class="kanban">
        ${cols.map((col) => {
          const items = state.tasks.filter((t) => t.status === col.key);
          return `
            <div class="kanban-col">
              <div class="kanban-col-header">
                <span>${esc(col.label)}</span>
                <span class="badge badge-muted">${items.length}</span>
              </div>
              ${items.length === 0
                ? '<div style="font-size:12.5px;color:var(--text-soft);padding:12px 4px;">No tasks in this column.</div>'
                : items.map((t) => `
                  <div class="task-card">
                    <div style="display:flex;justify-content:space-between;gap:8px;align-items:flex-start;">
                      <div class="task-card-title">${esc(t.title)}</div>
                      ${priorityBadge(t.priority)}
                    </div>
                    ${t.description ? `<div class="task-card-desc">${esc(t.description)}</div>` : ''}
                    <div style="font-size:12px;color:var(--text-muted);">
                      ${t.due_date ? `Due <strong class="num">${esc(t.due_date)}</strong>` : 'No due date'}
                      ${t.contact_name ? ` · ${esc(t.contact_name)}` : ''}
                    </div>
                    <div class="task-card-footer">
                      <button class="btn btn-secondary btn-sm" data-move-task="${esc(t.id)}" data-next="${col.next}">${col.nextLabel}</button>
                      <div style="display:inline-flex;gap:4px;">
                        <button class="btn btn-ghost btn-sm" data-edit-task="${esc(t.id)}">Edit</button>
                        <button class="btn btn-danger btn-sm" data-del-task="${esc(t.id)}">✕</button>
                      </div>
                    </div>
                  </div>
                `).join('')}
            </div>
          `;
        }).join('')}
      </div>
    `;

    document.getElementById('new-task-btn').onclick = () => openTaskModal(null);
    root.querySelectorAll('[data-move-task]').forEach((b) => {
      b.onclick = async () => {
        const t = state.tasks.find((x) => x.id === b.dataset.moveTask);
        if (!t) return;
        try {
          await api(`/tasks/${t.id}`, {
            method: 'PUT',
            body: JSON.stringify({
              title: t.title,
              description: t.description,
              status: b.dataset.next,
              priority: t.priority,
              due_date: t.due_date,
              assignee_id: t.assignee_id,
              contact_id: t.contact_id,
            }),
          });
          state.dashboard = null;
          await refreshCurrentRoute();
        } catch (err) {
          toast(err.message, 'error');
        }
      };
    });
    root.querySelectorAll('[data-edit-task]').forEach((b) => {
      b.onclick = () => {
        const t = state.tasks.find((x) => x.id === b.dataset.editTask);
        if (t) openTaskModal(t);
      };
    });
    root.querySelectorAll('[data-del-task]').forEach((b) => {
      b.onclick = async () => {
        if (!confirm('Delete this task?')) return;
        try {
          await api(`/tasks/${b.dataset.delTask}`, { method: 'DELETE' });
          state.dashboard = null;
          await refreshCurrentRoute();
        } catch (err) {
          toast(err.message, 'error');
        }
      };
    });
  }

  async function openTaskModal(t) {
    state.contacts = await api('/contacts');
    openModal({
      title: t ? 'Edit Task' : 'New Task',
      bodyHtml: `
        <form id="task-form" class="form-grid">
          <div class="form-field full">
            <label>Title</label>
            <input class="input" name="title" required value="${esc(t?.title || '')}" />
          </div>
          <div class="form-field">
            <label>Status</label>
            <select class="select" name="status">
              <option value="todo" ${(t?.status || 'todo') === 'todo' ? 'selected' : ''}>To Do</option>
              <option value="in_progress" ${t?.status === 'in_progress' ? 'selected' : ''}>In Progress</option>
              <option value="done" ${t?.status === 'done' ? 'selected' : ''}>Done</option>
            </select>
          </div>
          <div class="form-field">
            <label>Priority</label>
            <select class="select" name="priority">
              <option value="low" ${t?.priority === 'low' ? 'selected' : ''}>Low</option>
              <option value="medium" ${(t?.priority || 'medium') === 'medium' ? 'selected' : ''}>Medium</option>
              <option value="high" ${t?.priority === 'high' ? 'selected' : ''}>High</option>
            </select>
          </div>
          <div class="form-field">
            <label>Due Date</label>
            <input class="input" type="date" name="due_date" value="${esc(t?.due_date || '')}" />
          </div>
          <div class="form-field">
            <label>Related Contact</label>
            <select class="select" name="contact_id">
              <option value="">None</option>
              ${state.contacts.map((c) => `<option value="${esc(c.id)}" ${t?.contact_id === c.id ? 'selected' : ''}>${esc(c.name)}</option>`).join('')}
            </select>
          </div>
          <div class="form-field full">
            <label>Description</label>
            <textarea class="textarea" name="description">${esc(t?.description || '')}</textarea>
          </div>
        </form>
      `,
      footerHtml: `
        <button class="btn btn-secondary" type="button" id="task-cancel-btn">Cancel</button>
        <button class="btn btn-primary" type="submit" form="task-form">${t ? 'Save Task' : 'Create Task'}</button>
      `,
      onMount: () => {
        document.getElementById('task-cancel-btn').onclick = closeModal;
        document.getElementById('task-form').onsubmit = async (e) => {
          e.preventDefault();
          const fd = new FormData(e.target);
          const payload = {
            title: fd.get('title'),
            status: fd.get('status'),
            priority: fd.get('priority'),
            due_date: fd.get('due_date') || null,
            contact_id: fd.get('contact_id') || null,
            description: fd.get('description'),
          };
          try {
            if (t) {
              await api(`/tasks/${t.id}`, { method: 'PUT', body: JSON.stringify(payload) });
              toast('Task updated.', 'success');
            } else {
              await api('/tasks', { method: 'POST', body: JSON.stringify(payload) });
              toast('Task created.', 'success');
            }
            closeModal();
            state.dashboard = null;
            await refreshCurrentRoute();
          } catch (err) {
            toast(err.message, 'error');
          }
        };
      },
    });
  }

  // --- View 8: Settings ---

  function renderSettingsView(root) {
    if (window.BizzySettingsUI) {
      window.BizzySettingsUI.render(root, moduleCtx());
      return;
    }
    const s = state.settings;
    const isAdmin = state.user?.role === 'admin';
    const allMods = window.BizzyModules?.CATALOG || [];
    const enabledSet = new Set(s.enabled_modules || []);

    root.innerHTML = `
      <div class="card">
        <div class="card-header">
          <div>
            <h2 class="card-title">Industry Modules</h2>
            <p class="card-subtitle">Choose your primary industry and combine extra modules under one Bizzy workspace (e.g. Hotel + Restaurant, Retail + Wholesale + Courier)</p>
          </div>
          <span class="badge badge-sky">${enabledSet.size} of ${allMods.length} active</span>
        </div>
        <div class="card-body">
          <form id="modules-settings-form" style="display:flex;flex-direction:column;gap:14px;">
            <div class="form-field" style="max-width:380px;">
              <label>Primary Industry Module</label>
              <select class="select" name="primary_module" id="set-primary-mod" ${isAdmin ? '' : 'disabled'}>
                ${allMods.map((m) => `<option value="${esc(m.id)}" ${s.primary_module === m.id ? 'selected' : ''}>${esc(m.name)}</option>`).join('')}
              </select>
            </div>
            <div class="module-grid">
              ${allMods.map((m) => `
                <label class="module-option ${enabledSet.has(m.id) ? 'selected' : ''}">
                  <input type="checkbox" name="enabled_mod" value="${esc(m.id)}" ${enabledSet.has(m.id) ? 'checked' : ''} ${isAdmin ? '' : 'disabled'} />
                  <div>
                    <div style="font-weight:700;font-size:13px;">${esc(m.name)} ${s.primary_module === m.id ? '<span class="badge badge-primary" style="margin-left:4px;">Primary</span>' : ''}</div>
                    <div style="font-size:12px;color:var(--text-muted);">${esc(m.tagline)}</div>
                  </div>
                </label>
              `).join('')}
            </div>
            ${isAdmin ? `
              <div style="display:flex;align-items:center;justify-content:flex-end;gap:12px;flex-wrap:wrap;">
                <button class="btn btn-primary" type="submit">Save Industry Modules</button>
              </div>
            ` : ''}
          </form>
        </div>
      </div>

      <div class="grid-2">
        <div class="card">
          <div class="card-header">
            <div>
              <h2 class="card-title">Business Profile &amp; Billing Defaults</h2>
              <p class="card-subtitle">Shown on printable invoices, P&amp;L statements, and KPI formatting</p>
            </div>
          </div>
          <div class="card-body">
            <form id="settings-form" class="form-grid">
              <div class="form-field full">
                <label>Business Logo / Profile Image</label>
                <div class="logo-upload-row">
                  <img src="${esc(businessLogoSrc())}" alt="${esc(s.company_name)}" class="logo-upload-preview ${hasCustomLogo() ? 'is-custom' : ''}" id="settings-logo-preview" title="${isAdmin ? 'Click to upload business logo' : ''}" />
                  <div style="flex:1;min-width:0;">
                    ${isAdmin ? `
                      <div style="display:flex;gap:8px;flex-wrap:wrap;align-items:center;">
                        <button type="button" class="btn btn-secondary btn-sm" id="settings-logo-upload-btn">${hasCustomLogo() ? 'Change Logo' : 'Upload Logo'}</button>
                        ${hasCustomLogo() ? '<button type="button" class="btn btn-ghost btn-sm" id="settings-logo-remove-btn">Remove</button>' : ''}
                      </div>
                      <div style="font-size:11.5px;color:var(--text-muted);margin-top:5px;">PNG, JPG, or WebP · Displayed live on the navbar, invoices &amp; receipts</div>
                    ` : '<div style="font-size:12px;color:var(--text-muted);">Only administrators can change the business logo.</div>'}
                  </div>
                  <input type="file" id="settings-logo-input" accept="image/png,image/jpeg,image/webp,image/gif" style="display:none;" />
                </div>
              </div>
              <div class="form-field full">
                <label>Company Name</label>
                <input class="input" name="company_name" required value="${esc(s.company_name)}" ${isAdmin ? '' : 'disabled'} />
              </div>
              <div class="form-field full">
                <label>Tagline</label>
                <input class="input" name="tagline" value="${esc(s.tagline || '')}" ${isAdmin ? '' : 'disabled'} />
              </div>
              <div class="form-field">
                <label>Email</label>
                <input class="input" name="email" value="${esc(s.email || '')}" ${isAdmin ? '' : 'disabled'} />
              </div>
              <div class="form-field">
                <label>Phone</label>
                <input class="input" name="phone" value="${esc(s.phone || '')}" ${isAdmin ? '' : 'disabled'} />
              </div>
              <div class="form-field full">
                <label>Business Address</label>
                <input class="input" name="address" value="${esc(s.address || '')}" ${isAdmin ? '' : 'disabled'} />
              </div>
              <div class="form-field">
                <label>Tax / Registration ID</label>
                <input class="input" name="tax_id" value="${esc(s.tax_id || '')}" ${isAdmin ? '' : 'disabled'} />
              </div>
              <div class="form-field">
                <label>Invoice Prefix</label>
                <input class="input" name="invoice_prefix" value="${esc(s.invoice_prefix || 'INV')}" ${isAdmin ? '' : 'disabled'} />
              </div>
              <div class="form-field">
                <label>Currency Code</label>
                <input class="input" name="currency_code" value="${esc(s.currency_code || 'USD')}" ${isAdmin ? '' : 'disabled'} />
              </div>
              <div class="form-field">
                <label>Currency Symbol</label>
                <input class="input" name="currency_symbol" value="${esc(s.currency_symbol || '$')}" ${isAdmin ? '' : 'disabled'} />
              </div>
              <div class="form-field">
                <label>Default Tax Rate (%)</label>
                <input class="input num" type="number" step="0.1" min="0" max="100" name="default_tax_rate" value="${s.default_tax_rate}" ${isAdmin ? '' : 'disabled'} />
              </div>
              <div class="form-field">
                <label>Default Payment Terms (days)</label>
                <input class="input num" type="number" min="0" max="365" name="payment_terms_days" value="${s.payment_terms_days}" ${isAdmin ? '' : 'disabled'} />
              </div>
              ${isAdmin ? '<div class="form-field full"><button class="btn btn-primary" type="submit">Save Business Profile</button></div>' : ''}
            </form>
          </div>
        </div>

        <div style="display:flex;flex-direction:column;gap:18px;">
          <div class="card">
            <div class="card-header">
              <div>
                <h2 class="card-title">Team Members</h2>
                <p class="card-subtitle">Manage user accounts and workspace roles</p>
              </div>
              ${isAdmin ? `<button class="btn btn-primary btn-sm" id="add-user-btn">${ICONS.plus} Add User</button>` : ''}
            </div>
            <div class="card-body">
              <div class="stack-list">
                ${state.users.map((u) => `
                  <div class="list-item">
                    <div class="list-item-main">
                      <div class="list-item-title">${esc(u.full_name)} <span class="badge badge-primary">${esc(u.role)}</span> ${u.active ? '' : '<span class="badge badge-rose">Inactive</span>'}</div>
                      <div class="list-item-sub">${esc(u.email)}</div>
                    </div>
                    ${isAdmin && u.id !== state.user.id
                      ? `<button class="btn btn-danger btn-sm" data-del-user="${esc(u.id)}">Remove</button>`
                      : '<span style="font-size:12px;color:var(--text-soft);">You</span>'}
                  </div>
                `).join('')}
              </div>
            </div>
          </div>

          <div class="card">
            <div class="card-header">
              <div>
                <h2 class="card-title">Change Password</h2>
                <p class="card-subtitle">Update your personal login credentials</p>
              </div>
            </div>
            <div class="card-body">
              <form id="pw-form" class="form-grid">
                <div class="form-field full">
                  <label>Current Password</label>
                  <input class="input" type="password" name="current_password" required />
                </div>
                <div class="form-field full">
                  <label>New Password (min 8 chars)</label>
                  <input class="input" type="password" name="new_password" required minlength="8" />
                </div>
                <div class="form-field full">
                  <button class="btn btn-secondary" type="submit">Update Password</button>
                </div>
              </form>
            </div>
          </div>

          ${isAdmin ? `
            <div class="card">
              <div class="card-header">
                <div>
                  <h2 class="card-title">Data Backup &amp; Portability</h2>
                  <p class="card-subtitle">Your data belongs to you — export anytime</p>
                </div>
              </div>
              <div class="card-body" style="display:flex;gap:10px;flex-wrap:wrap;">
                <a class="btn btn-secondary" href="/api/settings/export.json">${ICONS.download} Export Full JSON Backup</a>
                <a class="btn btn-secondary" href="/api/transactions/export.csv">${ICONS.download} Export Ledger CSV</a>
              </div>
            </div>
          ` : ''}
        </div>
      </div>
    `;

    if (isAdmin) {
      const primSel = document.getElementById('set-primary-mod');
      primSel.onchange = () => {
        const cb = document.querySelector(`#modules-settings-form input[name="enabled_mod"][value="${primSel.value}"]`);
        if (cb) cb.checked = true;
      };
      document.getElementById('modules-settings-form').onsubmit = async (e) => {
        e.preventDefault();
        const fd = new FormData(e.target);
        const primary_module = String(fd.get('primary_module') || 'retail');
        const enabled_modules = Array.from(new Set([primary_module, ...fd.getAll('enabled_mod').map(String)]));
        try {
          state.settings = await api('/settings/modules', {
            method: 'PUT',
            body: JSON.stringify({
              primary_module,
              enabled_modules,
              seed_missing_demo: false,
            }),
          });
          state.dashboard = null;
          toast(`Industry modules updated (${state.settings.enabled_modules.length} active)!`, 'success');
          render();
        } catch (err) {
          toast(err.message, 'error');
        }
      };

      const saveSettingsLogo = async (logoDataUrl, msg) => {
        const form = document.getElementById('settings-form');
        const fd = new FormData(form);
        try {
          state.settings = await api('/settings', {
            method: 'PUT',
            body: JSON.stringify({
              company_name: fd.get('company_name') || s.company_name,
              tagline: fd.get('tagline'),
              logo_data_url: logoDataUrl,
              email: fd.get('email'),
              phone: fd.get('phone'),
              address: fd.get('address'),
              tax_id: fd.get('tax_id'),
              invoice_prefix: fd.get('invoice_prefix'),
              currency_code: fd.get('currency_code'),
              currency_symbol: fd.get('currency_symbol'),
              default_tax_rate: parseFloat(fd.get('default_tax_rate') || '0') || 0,
              payment_terms_days: parseInt(fd.get('payment_terms_days') || '30', 10) || 30,
            }),
          });
          toast(msg, 'success');
          render();
        } catch (err) {
          toast(err.message, 'error');
        }
      };

      const setLogoInput = document.getElementById('settings-logo-input');
      const pickSetLogo = () => setLogoInput.click();
      document.getElementById('settings-logo-upload-btn')?.addEventListener('click', pickSetLogo);
      document.getElementById('settings-logo-preview')?.addEventListener('click', pickSetLogo);
      setLogoInput?.addEventListener('change', async (e) => {
        const file = e.target.files?.[0];
        if (!file) return;
        try {
          const dataUrl = await readLogoFileToDataUrl(file);
          await saveSettingsLogo(dataUrl, 'Business logo updated across workspace!');
        } catch (err) {
          toast(err.message, 'error');
        }
      });
      document.getElementById('settings-logo-remove-btn')?.addEventListener('click', async () => {
        await saveSettingsLogo('', 'Business logo removed.');
      });

      document.getElementById('settings-form').onsubmit = async (e) => {
        e.preventDefault();
        const fd = new FormData(e.target);
        const payload = {
          company_name: fd.get('company_name'),
          tagline: fd.get('tagline'),
          email: fd.get('email'),
          phone: fd.get('phone'),
          address: fd.get('address'),
          tax_id: fd.get('tax_id'),
          invoice_prefix: fd.get('invoice_prefix'),
          currency_code: fd.get('currency_code'),
          currency_symbol: fd.get('currency_symbol'),
          default_tax_rate: parseFloat(fd.get('default_tax_rate') || '0') || 0,
          payment_terms_days: parseInt(fd.get('payment_terms_days') || '30', 10) || 30,
        };
        try {
          state.settings = await api('/settings', { method: 'PUT', body: JSON.stringify(payload) });
          toast('Business settings saved.', 'success');
          render();
        } catch (err) {
          toast(err.message, 'error');
        }
      };

      document.getElementById('add-user-btn').onclick = () => {
        openModal({
          title: 'Add Team Member',
          bodyHtml: `
            <form id="user-form" class="form-grid">
              <div class="form-field full">
                <label>Full Name</label>
                <input class="input" name="full_name" required />
              </div>
              <div class="form-field full">
                <label>Email</label>
                <input class="input" type="email" name="email" required />
              </div>
              <div class="form-field">
                <label>Role</label>
                <select class="select" name="role">
                  <option value="member">Member</option>
                  <option value="manager">Manager</option>
                  <option value="admin">Admin</option>
                </select>
              </div>
              <div class="form-field">
                <label>Initial Password (min 8 chars)</label>
                <input class="input" type="password" name="password" required minlength="8" />
              </div>
            </form>
          `,
          footerHtml: `
            <button class="btn btn-secondary" type="button" id="u-cancel">Cancel</button>
            <button class="btn btn-primary" type="submit" form="user-form">Create User</button>
          `,
          onMount: () => {
            document.getElementById('u-cancel').onclick = closeModal;
            document.getElementById('user-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await api('/settings/users', {
                  method: 'POST',
                  body: JSON.stringify(Object.fromEntries(fd.entries())),
                });
                toast('Team member created.', 'success');
                closeModal();
                await refreshCurrentRoute();
              } catch (err) {
                toast(err.message, 'error');
              }
            };
          },
        });
      };

      root.querySelectorAll('[data-del-user]').forEach((b) => {
        b.onclick = async () => {
          if (!confirm('Remove this user account?')) return;
          try {
            await api(`/settings/users/${b.dataset.delUser}`, { method: 'DELETE' });
            toast('User removed.');
            await refreshCurrentRoute();
          } catch (err) {
            toast(err.message, 'error');
          }
        };
      });
    }

    document.getElementById('pw-form').onsubmit = async (e) => {
      e.preventDefault();
      const fd = new FormData(e.target);
      try {
        await api('/settings/password', {
          method: 'POST',
          body: JSON.stringify(Object.fromEntries(fd.entries())),
        });
        toast('Password updated successfully.', 'success');
        e.target.reset();
      } catch (err) {
        toast(err.message, 'error');
      }
    };
  }

  // --- Badge Helpers ---

  function statusBadge(status) {
    const map = {
      paid: 'badge-emerald',
      sent: 'badge-sky',
      overdue: 'badge-rose',
      draft: 'badge-muted',
      cancelled: 'badge-muted',
    };
    return `<span class="badge ${map[status] || 'badge-muted'}">${esc(status)}</span>`;
  }

  function priorityBadge(priority) {
    const map = { high: 'badge-rose', medium: 'badge-amber', low: 'badge-muted' };
    return `<span class="badge ${map[priority] || 'badge-muted'}">${esc(priority)}</span>`;
  }

  window.addEventListener('keydown', (e) => {
    if (!state.authenticated) return;
    if (state.settings?.preferences?.operations?.keyboard_shortcuts_enabled === false) return;
    if (e.altKey && (e.key === 'a' || e.key === 'A')) {
      e.preventDefault();
      navigate(state.route === 'apps' ? 'dashboard' : 'apps');
    }
  });

  window.addEventListener('hashchange', () => {
    if (!state.authenticated) return;
    const h = window.location.hash.replace(/^#/, '');
    if (h && h !== state.route) {
      state.route = h;
      refreshCurrentRoute();
    }
  });

  document.addEventListener('visibilitychange', () => {
    if (!document.hidden && state.authenticated && !isUserEditing()) {
      refreshCurrentRoute({ silent: true });
    }
  });

  document.addEventListener('DOMContentLoaded', boot);
})();
