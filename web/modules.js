(() => {
  'use strict';

  const CATALOG = [
    {
      id: 'retail',
      name: 'Retail & Till PoS',
      shortName: 'Retail PoS',
      tagline: 'Fast till with cart, variants, split Cash/M-Pesa/Bank payments, returns & supplier POs',
      accent: 'linear-gradient(135deg, #1d4ed8 0%, #0284c7 55%, #06b6d4 100%)',
      subNav: [
        { id: 'pos', label: 'Till PoS' },
        { id: 'sales', label: 'Sales & Returns' },
        { id: 'pos_orders', label: 'Purchase Orders' },
      ],
      icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M6 2L3 6v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6l-3-4z"/><line x1="3" y1="6" x2="21" y2="6"/><path d="M16 10a4 4 0 0 1-8 0"/></svg>',
    },
    {
      id: 'wholesale',
      name: 'Wholesale & Bulk PoS',
      shortName: 'Wholesale',
      tagline: 'Sell by pack or unit with automatic quantity price breaks, trade credit limits & quotations',
      accent: 'linear-gradient(135deg, #1e40af 0%, #2563eb 55%, #38bdf8 100%)',
      subNav: [
        { id: 'pos', label: 'Bulk PoS' },
        { id: 'quotes', label: 'Quotations' },
        { id: 'sales', label: 'Wholesale Sales' },
      ],
      icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="1" y="3" width="15" height="13" rx="1"/><polygon points="16 8 20 8 23 11 23 16 16 16 16 8"/><circle cx="5.5" cy="18.5" r="2.5"/><circle cx="18.5" cy="18.5" r="2.5"/></svg>',
    },
    {
      id: 'restaurant',
      name: 'Restaurant & Kitchen',
      shortName: 'Restaurant',
      tagline: 'Menu PoS by table or takeaway, open tabs, live kitchen board & sold-out toggles',
      accent: 'linear-gradient(135deg, #0369a1 0%, #0ea5e9 55%, #22d3ee 100%)',
      subNav: [
        { id: 'pos', label: 'Menu PoS' },
        { id: 'kitchen', label: 'Kitchen Board & Tabs' },
        { id: 'tables', label: 'Tables' },
        { id: 'menu', label: 'Menu Manager' },
      ],
      icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M3 2v7c0 1.1.9 2 2 2h4a2 2 0 0 0 2-2V2"/><path d="M7 2v20"/><path d="M21 15V2v0a5 5 0 0 0-5 5v6c0 1.1.9 2 2 2h3zm0 0v7"/></svg>',
    },
    {
      id: 'hotel',
      name: 'Hotel & Lodging',
      shortName: 'Hotel',
      tagline: 'Date-based availability without double bookings, check-in/out, stay deposits & housekeeping',
      accent: 'linear-gradient(135deg, #1d4ed8 0%, #0891b2 60%, #2dd4bf 100%)',
      subNav: [
        { id: 'reception', label: 'Reception & Availability' },
        { id: 'bookings', label: 'Bookings' },
        { id: 'rooms', label: 'Rooms & Housekeeping' },
      ],
      icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M3 7v11m0-4h18m0 4v-8a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2"/><circle cx="7.5" cy="10.5" r="1.5"/></svg>',
    },
    {
      id: 'service',
      name: 'Services & Appointments',
      shortName: 'Services',
      tagline: 'Service PoS with staff attribution, automatic commissions & Complete & Charge bookings',
      accent: 'linear-gradient(135deg, #0f766e 0%, #0891b2 55%, #06b6d4 100%)',
      subNav: [
        { id: 'pos', label: 'Services PoS' },
        { id: 'appts', label: 'Appointments' },
        { id: 'comms', label: 'Staff Commissions' },
      ],
      icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76z"/></svg>',
    },
    {
      id: 'courier',
      name: 'Courier & Logistics',
      shortName: 'Courier',
      tagline: 'Book parcels, print BZY-COU waybills, assign fleet vehicles & collect pay-on-delivery',
      accent: 'linear-gradient(135deg, #1e3a8a 0%, #0284c7 55%, #22d3ee 100%)',
      subNav: [
        { id: 'dispatch', label: 'Dispatch Parcel' },
        { id: 'deliveries', label: 'Deliveries & Tracking' },
        { id: 'fleet', label: 'Fleet & Drivers' },
      ],
      icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 10c0 7-9 13-9 13s-9-6-9-13a9 9 0 0 1 18 0z"/><circle cx="12" cy="10" r="3"/></svg>',
    },
    {
      id: 'real_estate',
      name: 'Real Estate & Rentals',
      shortName: 'Real Estate',
      tagline: 'Buildings & units, active leases, rent collection with paid-until dates, arrears & deposits',
      accent: 'linear-gradient(135deg, #1d4ed8 0%, #0369a1 55%, #0ea5e9 100%)',
      subNav: [
        { id: 'leases', label: 'Leases & Rent' },
        { id: 'props', label: 'Properties & Units' },
      ],
      icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M3 21h18"/><path d="M5 21V7l8-4v18"/><path d="M19 21V11l-6-4"/><path d="M9 9h.01M9 13h.01M9 17h.01"/></svg>',
    },
    {
      id: 'manufacturing',
      name: 'Manufacturing & BOM',
      shortName: 'Manufacturing',
      tagline: 'BOM recipes, warehouses, manufacturing orders with QC gate, Quick Log & batch costing',
      accent: 'linear-gradient(135deg, #0c4a6e 0%, #0284c7 55%, #06b6d4 100%)',
      subNav: [
        { id: 'orders', label: 'Mfg Orders & QC' },
        { id: 'quick', label: 'Quick Log Batch' },
        { id: 'recipes', label: 'BOM Recipes' },
        { id: 'runs', label: 'Batch History' },
        { id: 'warehouses', label: 'Warehouses' },
      ],
      icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M2 20a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2V8l-7 5V8l-7 5V4a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2z"/></svg>',
    },
  ];

  // Persistent client-side sub-state per module
  const modState = {
    tab: {
      retail: 'pos',
      wholesale: 'pos',
      restaurant: 'pos',
      hotel: 'reception',
      service: 'pos',
      courier: 'dispatch',
      real_estate: 'leases',
      manufacturing: 'orders',
    },
    retailCart: [],
    wholesaleCart: [],
    restaurantCart: [],
    serviceCart: [],
    restCategory: 'All',
    availRooms: null,
    availCheckIn: '',
    availCheckOut: '',
  };

  function getMeta(id) {
    return CATALOG.find((m) => m.id === id) || CATALOG[0];
  }

  // --- Shared Split-Payment Picker (Cash / M-Pesa / Bank / Split) ---

  function mountPaymentPicker(container, totalCents, ctx, options = {}) {
    const mode = options.defaultMode || ctx.state.settings?.preferences?.operations?.default_payment_account || 'Mpesa';
    const allowCustomTotal = Boolean(options.allowPartial);
    const initialAmt = options.initialCents !== undefined ? options.initialCents : totalCents;

    container.dataset.payMode = mode;
    container.innerHTML = `
      <div class="pay-picker">
        <div style="display:flex;justify-content:space-between;align-items:center;">
          <span style="font-size:12px;font-weight:700;color:var(--text-muted);">PAYMENT ACCOUNT</span>
          <span class="num" style="font-size:12px;font-weight:700;color:var(--primary);" data-pay-target>
            ${allowCustomTotal ? `Max ${ctx.esc(ctx.formatMoney(totalCents))}` : `Total ${ctx.esc(ctx.formatMoney(totalCents))}`}
          </span>
        </div>
        <div class="pay-tabs">
          <button type="button" class="pay-tab ${mode === 'Cash' ? 'active' : ''}" data-pm="Cash">Cash</button>
          <button type="button" class="pay-tab ${mode === 'Mpesa' ? 'active' : ''}" data-pm="Mpesa">M-Pesa</button>
          <button type="button" class="pay-tab ${mode === 'Bank' ? 'active' : ''}" data-pm="Bank">Bank</button>
          <button type="button" class="pay-tab ${mode === 'Split' ? 'active' : ''}" data-pm="Split">Split</button>
        </div>
        <div data-pay-fields></div>
      </div>
    `;

    function renderFields(activeMode) {
      container.dataset.payMode = activeMode;
      container.querySelectorAll('.pay-tab').forEach((b) => {
        b.classList.toggle('active', b.dataset.pm === activeMode);
      });
      const fields = container.querySelector('[data-pay-fields]');
      if (activeMode === 'Split') {
        const half = Math.floor(initialAmt / 2);
        const rem = initialAmt - half;
        fields.innerHTML = `
          <div class="form-grid" style="gap:8px;">
            <div class="form-field">
              <label>Cash (${ctx.esc(ctx.state.settings.currency_symbol)})</label>
              <input class="input num" type="number" step="0.01" min="0" data-split-cash value="${ctx.centsToInput(half)}" />
            </div>
            <div class="form-field">
              <label>M-Pesa (${ctx.esc(ctx.state.settings.currency_symbol)})</label>
              <input class="input num" type="number" step="0.01" min="0" data-split-mpesa value="${ctx.centsToInput(rem)}" />
            </div>
            <div class="form-field">
              <label>Bank (${ctx.esc(ctx.state.settings.currency_symbol)})</label>
              <input class="input num" type="number" step="0.01" min="0" data-split-bank value="0.00" />
            </div>
            <div class="form-field">
              <label>M-Pesa Code (optional)</label>
              <input class="input" data-mpesa-code placeholder="e.g. UB91KX22PL" />
            </div>
          </div>
        `;
      } else {
        fields.innerHTML = `
          <div class="form-grid" style="gap:8px;">
            ${allowCustomTotal ? `
              <div class="form-field ${activeMode === 'Mpesa' ? '' : 'full'}">
                <label>Amount Paid Now (${ctx.esc(ctx.state.settings.currency_symbol)})</label>
                <input class="input num" type="number" step="0.01" min="0" data-single-amt value="${ctx.centsToInput(initialAmt)}" />
              </div>
            ` : `<input type="hidden" data-single-amt value="${ctx.centsToInput(totalCents)}" />`}
            ${activeMode === 'Mpesa' ? `
              <div class="form-field ${allowCustomTotal ? '' : 'full'}">
                <label>M-Pesa Confirmation Code (optional)</label>
                <input class="input" data-mpesa-code placeholder="e.g. UB91KX22PL" />
              </div>
            ` : ''}
          </div>
        `;
      }
      window.BizzyPayments?.enhancePaymentPicker(container, ctx, options);
    }

    container.querySelectorAll('.pay-tab').forEach((btn) => {
      btn.onclick = () => renderFields(btn.dataset.pm);
    });
    renderFields(mode);
  }

  function readPaymentPicker(container, ctx) {
    const mode = container.dataset.payMode || 'Cash';
    const code = (container.querySelector('[data-mpesa-code]')?.value || '').trim().toUpperCase();
    if (mode === 'Split') {
      const parts = [];
      const c = ctx.parseMoneyToCents(container.querySelector('[data-split-cash]')?.value);
      const m = ctx.parseMoneyToCents(container.querySelector('[data-split-mpesa]')?.value);
      const b = ctx.parseMoneyToCents(container.querySelector('[data-split-bank]')?.value);
      if (c > 0) parts.push({ account: 'Cash', amount_cents: c, mpesa_code: '' });
      if (m > 0) parts.push({ account: 'Mpesa', amount_cents: m, mpesa_code: code });
      if (b > 0) parts.push({ account: 'Bank', amount_cents: b, mpesa_code: '' });
      return parts;
    }
    const amt = ctx.parseMoneyToCents(container.querySelector('[data-single-amt]')?.value);
    if (amt <= 0) return [];
    return [{ account: mode, amount_cents: amt, mpesa_code: mode === 'Mpesa' ? code : '' }];
  }

  // --- Move Money Modal (Cash <-> M-Pesa <-> Bank) ---

  async function openMoveMoneyModal(ctx) {
    const data = await ctx.api('/money/accounts');
    const a = data.accounts;
    ctx.openModal({
      title: 'Move Money Between Accounts',
      bodyHtml: `
        <div class="money-strip" style="grid-template-columns:repeat(3,1fr);margin-bottom:16px;">
          <div class="money-pill"><div><div class="money-pill-label">Cash</div><div class="money-pill-val num">${ctx.esc(ctx.formatMoney(a.cash_cents))}</div></div></div>
          <div class="money-pill"><div><div class="money-pill-label">M-Pesa</div><div class="money-pill-val num">${ctx.esc(ctx.formatMoney(a.mpesa_cents))}</div></div></div>
          <div class="money-pill"><div><div class="money-pill-label">Bank</div><div class="money-pill-val num">${ctx.esc(ctx.formatMoney(a.bank_cents))}</div></div></div>
        </div>
        <form id="move-money-form" class="form-grid">
          <div class="form-field">
            <label>From Account</label>
            <select class="select" name="from_account">
              <option value="Cash">Cash</option>
              <option value="Mpesa">M-Pesa</option>
              <option value="Bank">Bank</option>
            </select>
          </div>
          <div class="form-field">
            <label>To Account</label>
            <select class="select" name="to_account">
              <option value="Bank" selected>Bank</option>
              <option value="Mpesa">M-Pesa</option>
              <option value="Cash">Cash</option>
            </select>
          </div>
          <div class="form-field">
            <label>Transfer Amount (${ctx.esc(ctx.state.settings.currency_symbol)})</label>
            <input class="input num" type="number" step="0.01" min="0.01" name="amount" required placeholder="0.00" />
          </div>
          <div class="form-field">
            <label>Transaction Fee (optional, booked as expense)</label>
            <input class="input num" type="number" step="0.01" min="0" name="fee" value="0.00" />
          </div>
          <div class="form-field">
            <label>Reference / M-Pesa Code</label>
            <input class="input" name="reference" placeholder="e.g. Deposit slip #412" />
          </div>
          <div class="form-field">
            <label>Date</label>
            <input class="input" type="date" name="transfer_date" value="${ctx.todayIso()}" />
          </div>
          <div class="form-field full">
            <label>Notes</label>
            <input class="input" name="notes" placeholder="e.g. Banked today's till cash" />
          </div>
        </form>
      `,
      footerHtml: `
        <button class="btn btn-secondary" type="button" id="mm-cancel">Cancel</button>
        <button class="btn btn-primary" type="submit" form="move-money-form">Transfer Funds</button>
      `,
      onMount: () => {
        document.getElementById('mm-cancel').onclick = ctx.closeModal;
        document.getElementById('move-money-form').onsubmit = async (e) => {
          e.preventDefault();
          const fd = new FormData(e.target);
          try {
            await ctx.api('/money/transfer', {
              method: 'POST',
              body: JSON.stringify({
                from_account: fd.get('from_account'),
                to_account: fd.get('to_account'),
                amount_cents: ctx.parseMoneyToCents(fd.get('amount')),
                fee_cents: ctx.parseMoneyToCents(fd.get('fee')),
                reference: fd.get('reference'),
                notes: fd.get('notes'),
                transfer_date: fd.get('transfer_date'),
              }),
            });
            ctx.toast('Funds transferred successfully!', 'success');
            ctx.closeModal();
            ctx.state.dashboard = null;
            await ctx.refreshCurrentRoute();
          } catch (err) {
            ctx.toast(err.message, 'error');
          }
        };
      },
    });
  }

  // --- Shared Receipt Modal ---

  function openReceiptModal(sale, ctx, titleOverride = 'Sales Receipt') {
    if (window.BizzyDocStudio) {
      const lower = String(titleOverride || '').toLowerCase();
      const docType = lower.includes('quotation') || lower.includes('quote')
        ? 'quotation'
        : lower.includes('invoice')
          ? 'invoice'
          : 'pos_receipt';
      window.BizzyDocStudio.openDocumentPrintModal(
        docType,
        { ...sale, title_override: titleOverride },
        ctx,
        { title: `${titleOverride} · ${sale.sale_code || sale.quote_no || ''}` },
      );
      return;
    }
    const s = ctx.state.settings;
    ctx.openModal({
      title: `${titleOverride} · ${sale.sale_code || sale.quote_no || ''}`,
      bodyHtml: `
        <div class="invoice-sheet" style="padding:24px;">
          <div class="invoice-sheet-header" style="padding-bottom:14px;margin-bottom:16px;">
            <div class="invoice-brand-row">
              <img src="${ctx.esc(ctx.businessLogoSrc())}" alt="${ctx.esc(s.company_name)}" class="brand-logo ${ctx.hasCustomLogo() ? 'is-custom' : ''}" />
              <div>
                <h2 style="margin:0;font-size:18px;">${ctx.esc(s.company_name)}</h2>
                <div style="font-size:12px;color:#475569;">${ctx.esc(s.phone || s.email || '')}</div>
              </div>
            </div>
            <div style="text-align:right;" class="num">
              <div style="font-weight:800;color:#0284c7;">${ctx.esc(titleOverride.toUpperCase())}</div>
              <div style="font-weight:700;">${ctx.esc(sale.sale_code || sale.quote_no)}</div>
              <div style="font-size:12px;color:#64748b;">${ctx.esc(sale.sale_date || sale.valid_until || ctx.todayIso())}</div>
            </div>
          </div>
          <div style="margin-bottom:14px;font-size:13px;">
            <strong>Customer:</strong> ${ctx.esc(sale.customer_name || 'Walk-in Customer')}
            ${sale.served_by ? ` · <strong>Served by:</strong> ${ctx.esc(sale.served_by)}` : ''}
          </div>
          <table>
            <thead><tr><th>Item</th><th class="text-right">Qty</th><th class="text-right">Unit</th><th class="text-right">Total</th></tr></thead>
            <tbody>
              ${(sale.items || []).map((it) => `
                <tr>
                  <td>${ctx.esc(it.name)}${it.variant ? ` <span style="color:#64748b;font-size:12px;">(${ctx.esc(it.variant)})</span>` : ''}</td>
                  <td class="text-right num">${it.quantity}</td>
                  <td class="text-right num">${ctx.esc(ctx.formatMoney(it.unit_price_cents))}</td>
                  <td class="text-right num" style="font-weight:600;">${ctx.esc(ctx.formatMoney(it.line_total_cents))}</td>
                </tr>
              `).join('')}
            </tbody>
          </table>
          <div class="invoice-totals-box num">
            <div class="invoice-totals-row"><span>Subtotal</span><span>${ctx.esc(ctx.formatMoney(sale.subtotal_cents))}</span></div>
            ${sale.discount_cents > 0 ? `<div class="invoice-totals-row"><span>Discount</span><span>-${ctx.esc(ctx.formatMoney(sale.discount_cents))}</span></div>` : ''}
            <div class="invoice-totals-row grand"><span>Total</span><span>${ctx.esc(ctx.formatMoney(sale.total_cents))}</span></div>
            ${sale.payment_summary ? `<div class="invoice-totals-row" style="font-size:12.5px;color:#475569;"><span>Paid (${ctx.esc(sale.payment_summary)})</span><span>${ctx.esc(ctx.formatMoney(sale.amount_paid_cents))}</span></div>` : ''}
          </div>
        </div>
      `,
      footerHtml: `
        <button class="btn btn-secondary" id="rcpt-close">Close</button>
        <button class="btn btn-primary" id="rcpt-print">Print Receipt</button>
      `,
      onMount: () => {
        document.getElementById('rcpt-close').onclick = ctx.closeModal;
        document.getElementById('rcpt-print').onclick = () => window.print();
      },
    });
  }

  // =========================================================================
  // 1. RETAIL MODULE (Till PoS, Sales & Returns, Supplier Purchase Orders)
  // =========================================================================

  async function renderRetail(root, ctx) {
    const [overview, products, contacts] = await Promise.all([
      ctx.api('/modules/retail/overview'),
      ctx.api('/products?kind=product'),
      ctx.api('/contacts'),
    ]);
    const tab = modState.tab.retail;
    const k = overview.kpis;
    const suppliers = contacts.filter((c) => c.kind === 'supplier' || c.kind === 'both');

    root.innerHTML = `
      <section class="kpi-grid">
        <div class="kpi-card"><span class="kpi-label">Today's Till Sales</span><div class="kpi-value num">${ctx.esc(ctx.formatMoney(k.today_sales_cents))}</div><span class="kpi-meta">${k.today_count} sale(s) today</span></div>
        <div class="kpi-card"><span class="kpi-label">Active Products</span><div class="kpi-value num">${products.length}</div><span class="kpi-meta">Physical stocked catalog</span></div>
        <div class="kpi-card"><span class="kpi-label">Low Stock Alerts</span><div class="kpi-value num" style="color:${k.low_stock_count > 0 ? 'var(--amber)' : 'var(--emerald)'};">${k.low_stock_count}</div><span class="kpi-meta">At or below reorder level</span></div>
        <div class="kpi-card"><span class="kpi-label">Pending Supplier POs</span><div class="kpi-value num">${k.pending_purchase_orders}</div><span class="kpi-meta">Awaiting stock receipt</span></div>
      </section>

      <div class="toolbar">
        <div class="sub-tabs">
          <button data-rtab="pos" class="${tab === 'pos' ? 'active' : ''}">Till PoS</button>
          <button data-rtab="sales" class="${tab === 'sales' ? 'active' : ''}">Sales &amp; Returns (${overview.sales.length})</button>
          <button data-rtab="pos_orders" class="${tab === 'pos_orders' ? 'active' : ''}">Purchase Orders (${overview.purchase_orders.length})</button>
        </div>
        ${tab === 'pos_orders' ? '<button class="btn btn-primary btn-sm" id="new-po-btn">+ New Purchase Order</button>' : ''}
      </div>
      <div id="retail-tab-body"></div>
    `;

    root.querySelectorAll('[data-rtab]').forEach((b) => {
      b.onclick = () => {
        modState.tab.retail = b.dataset.rtab;
        renderRetail(root, ctx);
      };
    });

    const body = document.getElementById('retail-tab-body');

    if (tab === 'pos') {
      const subtotal = modState.retailCart.reduce((a, x) => a + x.unit_price_cents * x.quantity, 0);
      body.innerHTML = `
        <div class="pos-layout">
          <div class="card">
            <div class="card-header">
              <div><h2 class="card-title">Product Catalog</h2><p class="card-subtitle">Click a product to add to till cart</p></div>
              <input class="input" id="retail-search" style="width:220px;" placeholder="Search SKU or name..." />
            </div>
            <div class="card-body">
              <div class="pos-grid" id="retail-prod-grid"></div>
            </div>
          </div>

          <div class="card pos-cart">
            <div class="card-header">
              <h2 class="card-title">Till Cart (${modState.retailCart.reduce((a, b) => a + b.quantity, 0)})</h2>
              ${modState.retailCart.length ? '<button class="btn btn-ghost btn-sm" id="clear-retail-cart">Clear</button>' : ''}
            </div>
            <div class="card-body" style="display:flex;flex-direction:column;gap:12px;">
              <div class="form-field">
                <label>Customer (optional)</label>
                <select class="select" id="retail-customer">
                  <option value="">Walk-in Customer</option>
                  ${contacts.filter((c) => c.kind !== 'supplier').map((c) => `<option value="${ctx.esc(c.id)}">${ctx.esc(c.name)}</option>`).join('')}
                </select>
              </div>
              <div id="retail-cart-lines">
                ${modState.retailCart.length === 0
                  ? '<div class="empty-state" style="padding:20px 8px;"><p>Tap items on the left to ring up a sale.</p></div>'
                  : modState.retailCart.map((it, idx) => `
                    <div class="cart-line">
                      <div style="min-width:0;flex:1;">
                        <div style="font-weight:600;font-size:13px;">${ctx.esc(it.name)}${it.variant ? ` <span class="badge badge-primary">${ctx.esc(it.variant)}</span>` : ''}</div>
                        <div class="num" style="font-size:12px;color:var(--text-muted);">${ctx.esc(ctx.formatMoney(it.unit_price_cents))} × ${it.quantity} = <strong>${ctx.esc(ctx.formatMoney(it.unit_price_cents * it.quantity))}</strong></div>
                      </div>
                      <div style="display:flex;align-items:center;gap:4px;">
                        <button class="btn btn-secondary btn-sm" data-rc-dec="${idx}">−</button>
                        <button class="btn btn-secondary btn-sm" data-rc-inc="${idx}">+</button>
                      </div>
                    </div>
                  `).join('')}
              </div>
              <div class="form-field">
                <label>Discount (${ctx.esc(ctx.state.settings.currency_symbol)})</label>
                <input class="input num" type="number" step="0.01" min="0" id="retail-discount" value="0.00" />
              </div>
              <div id="retail-pay-box"></div>
              <button class="btn btn-primary" id="complete-retail-sale" ${modState.retailCart.length === 0 ? 'disabled' : ''}>
                Complete Sale · <span class="num" id="retail-total-label">${ctx.esc(ctx.formatMoney(subtotal))}</span>
              </button>
            </div>
          </div>
        </div>
      `;

      const payBox = document.getElementById('retail-pay-box');
      const discEl = document.getElementById('retail-discount');
      const syncPayTotal = () => {
        const disc = Math.min(subtotal, Math.max(0, ctx.parseMoneyToCents(discEl.value)));
        const tot = subtotal - disc;
        document.getElementById('retail-total-label').textContent = ctx.formatMoney(tot);
        mountPaymentPicker(payBox, tot, ctx, { defaultMode: payBox.dataset.payMode || 'Mpesa' });
      };
      syncPayTotal();
      discEl.oninput = syncPayTotal;

      const renderGrid = (q = '') => {
        const needle = q.trim().toLowerCase();
        const filtered = products.filter((p) => !needle || p.name.toLowerCase().includes(needle) || p.sku.toLowerCase().includes(needle));
        const gridEl = document.getElementById('retail-prod-grid');
        if (products.length === 0) {
          gridEl.innerHTML = `<div class="empty-state" style="grid-column:1/-1;"><h3>No products in inventory yet</h3><p>Add your real stocked products to ring up till sales.</p><button type="button" class="btn btn-primary btn-sm" id="retail-quick-add-prod">+ Add Product</button></div>`;
          document.getElementById('retail-quick-add-prod').onclick = () => ctx.openProductModal(null, 'product');
          return;
        }
        gridEl.innerHTML = filtered.length === 0
          ? '<div class="empty-state" style="grid-column:1/-1;"><p>No matching products.</p></div>'
          : filtered.map((p) => `
            <button type="button" class="pos-tile" data-add-prod="${ctx.esc(p.id)}" ${p.stock_qty <= 0 ? 'disabled' : ''}>
              <div class="pos-tile-title">${ctx.esc(p.name)}</div>
              <div class="pos-tile-price num">${ctx.esc(ctx.formatMoney(p.unit_price_cents))}</div>
              <div class="pos-tile-meta num">${ctx.esc(p.sku)} · ${p.stock_qty <= 0 ? 'Out of stock' : `${p.stock_qty} in stock`}</div>
              ${p.variants?.length ? `<span class="badge badge-sky" style="align-self:flex-start;">${p.variants.length} variants</span>` : ''}
            </button>
          `).join('');

        document.querySelectorAll('[data-add-prod]').forEach((b) => {
          b.onclick = () => {
            const prod = products.find((x) => x.id === b.dataset.addProd);
            if (!prod) return;
            const addToCart = (variantName = '', priceHike = 0) => {
              const inCartForProd = modState.retailCart.filter((x) => x.product_id === prod.id).reduce((s, x) => s + x.quantity, 0);
              if (inCartForProd + 1 > prod.stock_qty) {
                ctx.toast(`Only ${prod.stock_qty} units of ${prod.name} available in stock.`, 'error');
                return;
              }
              const existing = modState.retailCart.find((x) => x.product_id === prod.id && x.variant === variantName);
              if (existing) existing.quantity += 1;
              else modState.retailCart.push({ product_id: prod.id, name: prod.name, variant: variantName, quantity: 1, unit_price_cents: prod.unit_price_cents + priceHike });
              renderRetail(root, ctx);
            };
            if (prod.variants && prod.variants.length > 0) {
              ctx.openModal({
                title: `Select Variant · ${prod.name}`,
                bodyHtml: `<div class="stack-list">${prod.variants.map((v, i) => `
                  <button type="button" class="list-item" style="cursor:pointer;width:100%;text-align:left;" data-pick-var="${i}">
                    <div class="list-item-main"><div class="list-item-title">${ctx.esc(v.name)}</div><div class="list-item-sub num">${v.price_hike_cents ? `+${ctx.esc(ctx.formatMoney(v.price_hike_cents))}` : 'Base price'}</div></div>
                    <strong class="num">${ctx.esc(ctx.formatMoney(prod.unit_price_cents + (v.price_hike_cents || 0)))}</strong>
                  </button>`).join('')}</div>`,
                onMount: () => {
                  document.querySelectorAll('[data-pick-var]').forEach((vb) => {
                    vb.onclick = () => {
                      const v = prod.variants[Number(vb.dataset.pickVar)];
                      ctx.closeModal();
                      addToCart(v.name, v.price_hike_cents || 0);
                    };
                  });
                },
              });
            } else {
              addToCart();
            }
          };
        });
      };
      renderGrid();
      document.getElementById('retail-search').oninput = (e) => renderGrid(e.target.value);
      document.getElementById('clear-retail-cart')?.addEventListener('click', () => {
        modState.retailCart = [];
        renderRetail(root, ctx);
      });
      body.querySelectorAll('[data-rc-dec]').forEach((b) => {
        b.onclick = () => {
          const idx = Number(b.dataset.rcDec);
          modState.retailCart[idx].quantity -= 1;
          if (modState.retailCart[idx].quantity <= 0) modState.retailCart.splice(idx, 1);
          renderRetail(root, ctx);
        };
      });
      body.querySelectorAll('[data-rc-inc]').forEach((b) => {
        b.onclick = () => {
          const idx = Number(b.dataset.rcInc);
          const item = modState.retailCart[idx];
          const prod = products.find((p) => p.id === item.product_id);
          const curQty = modState.retailCart.filter((x) => x.product_id === item.product_id).reduce((s, x) => s + x.quantity, 0);
          if (prod && curQty + 1 > prod.stock_qty) {
            ctx.toast('Stock limit reached.', 'error');
            return;
          }
          item.quantity += 1;
          renderRetail(root, ctx);
        };
      });
      document.getElementById('complete-retail-sale').onclick = async () => {
        const discount_cents = Math.min(subtotal, Math.max(0, ctx.parseMoneyToCents(discEl.value)));
        const payments = readPaymentPicker(payBox, ctx);
        try {
          const sale = await ctx.api('/modules/retail/sales', {
            method: 'POST',
            body: JSON.stringify({
              contact_id: document.getElementById('retail-customer').value || null,
              items: modState.retailCart,
              discount_cents,
              payments,
            }),
          });
          modState.retailCart = [];
          ctx.state.dashboard = null;
          ctx.toast(`Sale ${sale.sale_code} completed! Stock & balances updated.`, 'success');
          await renderRetail(root, ctx);
          if (ctx.state.settings?.preferences?.operations?.auto_open_receipt !== false) {
            openReceiptModal(sale, ctx);
          }
        } catch (err) {
          ctx.toast(err.message, 'error');
        }
      };
    } else if (tab === 'sales') {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Receipt #</th><th>Date</th><th>Customer</th><th>Payment</th><th class="text-right">Total</th><th class="text-right">Actions</th></tr></thead>
          <tbody>
            ${overview.sales.length === 0 ? '<tr><td colspan="6"><div class="empty-state"><p>No retail till sales recorded yet.</p></div></td></tr>' : overview.sales.map((s) => `
              <tr>
                <td class="num" style="font-weight:700;">${ctx.esc(s.sale_code)} ${s.returned ? '<span class="badge badge-rose">RETURNED</span>' : ''}</td>
                <td class="num">${ctx.esc(s.sale_date)}</td>
                <td>${ctx.esc(s.customer_name)}</td>
                <td><span class="badge badge-sky">${ctx.esc(s.payment_summary)}</span></td>
                <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(s.total_cents))}</td>
                <td class="text-right">
                  <div style="display:inline-flex;gap:6px;">
                    <button class="btn btn-secondary btn-sm" data-reprint="${ctx.esc(s.id)}">Receipt</button>
                    ${!s.returned ? `<button class="btn btn-danger btn-sm" data-return="${ctx.esc(s.id)}">Return</button>` : ''}
                  </div>
                </td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;
      body.querySelectorAll('[data-reprint]').forEach((b) => {
        b.onclick = () => {
          const sale = overview.sales.find((x) => x.id === b.dataset.reprint);
          if (sale) openReceiptModal(sale, ctx);
        };
      });
      body.querySelectorAll('[data-return]').forEach((b) => {
        b.onclick = () => {
          const sale = overview.sales.find((x) => x.id === b.dataset.return);
          if (!sale) return;
          ctx.openModal({
            title: `Return & Refund · ${sale.sale_code}`,
            bodyHtml: `
              <form id="ret-form" class="form-grid">
                <div class="form-field full"><p style="margin:0;color:var(--text-muted);">Refund amount: <strong class="num">${ctx.esc(ctx.formatMoney(sale.amount_paid_cents))}</strong></p></div>
                <div class="form-field"><label>Refund From Account</label><select class="select" name="refund_account"><option value="Cash">Cash</option><option value="Mpesa">M-Pesa</option><option value="Bank">Bank</option></select></div>
                <div class="form-field" style="justify-content:end;"><label class="checkbox-row"><input type="checkbox" name="restock" checked /><span>Restock returned units</span></label></div>
                <div class="form-field full"><label>Return Reason</label><input class="input" name="reason" required placeholder="e.g. Defective item / customer exchange" /></div>
              </form>
            `,
            footerHtml: `<button class="btn btn-secondary" type="button" id="ret-cancel">Cancel</button><button class="btn btn-danger" type="submit" form="ret-form">Confirm Return</button>`,
            onMount: () => {
              document.getElementById('ret-cancel').onclick = ctx.closeModal;
              document.getElementById('ret-form').onsubmit = async (e) => {
                e.preventDefault();
                const fd = new FormData(e.target);
                try {
                  await ctx.api(`/modules/retail/sales/${sale.id}/return`, {
                    method: 'POST',
                    body: JSON.stringify({
                      refund_account: fd.get('refund_account'),
                      restock: fd.get('restock') === 'on',
                      reason: fd.get('reason'),
                    }),
                  });
                  ctx.toast('Return processed, stock restored & refund recorded.', 'success');
                  ctx.closeModal();
                  ctx.state.dashboard = null;
                  renderRetail(root, ctx);
                } catch (err) {
                  ctx.toast(err.message, 'error');
                }
              };
            },
          });
        };
      });
    } else {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>PO Code</th><th>Supplier</th><th>Items</th><th>Status</th><th class="text-right">Total</th><th class="text-right">Action</th></tr></thead>
          <tbody>
            ${overview.purchase_orders.length === 0 ? '<tr><td colspan="6"><div class="empty-state"><p>No supplier purchase orders yet.</p></div></td></tr>' : overview.purchase_orders.map((po) => `
              <tr>
                <td class="num" style="font-weight:700;">${ctx.esc(po.po_code)}</td>
                <td>${ctx.esc(po.supplier_name)}</td>
                <td style="font-size:12.5px;">${po.items.map((i) => `${ctx.esc(i.name)} × ${i.quantity}`).join(', ')}</td>
                <td><span class="badge ${po.status === 'received' ? 'badge-emerald' : 'badge-amber'}">${ctx.esc(po.status)}</span></td>
                <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(po.total_cents))}</td>
                <td class="text-right">
                  ${po.status === 'pending' ? `<button class="btn btn-success btn-sm" data-receive-po="${ctx.esc(po.id)}">Receive into Stock</button>` : `<span style="font-size:12px;color:var(--text-soft);">Received (${ctx.esc(po.paid_account)})</span>`}
                </td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;
      document.getElementById('new-po-btn').onclick = () => {
        if (products.length === 0) {
          ctx.toast('Add at least one physical product in Inventory before creating a purchase order.', 'error');
          return;
        }
        ctx.openModal({
          title: 'Create Supplier Purchase Order',
          bodyHtml: `
            <form id="po-form" class="form-grid">
              <div class="form-field"><label>Supplier</label><select class="select" name="supplier_id"><option value="">Custom Supplier</option>${suppliers.map((s) => `<option value="${ctx.esc(s.id)}">${ctx.esc(s.name)}</option>`).join('')}</select></div>
              <div class="form-field"><label>Pay From Account on Receipt</label><select class="select" name="paid_account"><option value="Bank">Bank</option><option value="Mpesa">M-Pesa</option><option value="Cash">Cash</option></select></div>
              <div class="form-field full"><label>Product</label><select class="select" name="product_id" id="po-prod" required>${products.map((p) => `<option value="${ctx.esc(p.id)}" data-cost="${p.unit_cost_cents}" data-name="${ctx.esc(p.name)}">${ctx.esc(p.name)} (Stock: ${p.stock_qty})</option>`).join('')}</select></div>
              <div class="form-field"><label>Order Quantity</label><input class="input num" type="number" min="1" name="quantity" value="1" required /></div>
              <div class="form-field"><label>Unit Cost (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0" name="unit_cost" id="po-cost" value="${products[0] ? ctx.centsToInput(products[0].unit_cost_cents) : '0.00'}" required /></div>
              <div class="form-field full"><label>Notes</label><input class="input" name="notes" placeholder="Expected delivery notes" /></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="po-cancel">Cancel</button><button class="btn btn-primary" type="submit" form="po-form">Create PO</button>`,
          onMount: () => {
            document.getElementById('po-cancel').onclick = ctx.closeModal;
            const pSel = document.getElementById('po-prod');
            pSel.onchange = () => {
              const opt = pSel.options[pSel.selectedIndex];
              document.getElementById('po-cost').value = ctx.centsToInput(Number(opt.dataset.cost || 0));
            };
            document.getElementById('po-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              const opt = pSel.options[pSel.selectedIndex];
              try {
                await ctx.api('/modules/retail/purchase-orders', {
                  method: 'POST',
                  body: JSON.stringify({
                    supplier_id: fd.get('supplier_id') || null,
                    paid_account: fd.get('paid_account'),
                    notes: fd.get('notes'),
                    items: [{
                      product_id: fd.get('product_id'),
                      name: opt.dataset.name,
                      quantity: parseInt(fd.get('quantity'), 10),
                      unit_cost_cents: ctx.parseMoneyToCents(fd.get('unit_cost')),
                    }],
                  }),
                });
                ctx.toast('Purchase order created.', 'success');
                ctx.closeModal();
                renderRetail(root, ctx);
              } catch (err) {
                ctx.toast(err.message, 'error');
              }
            };
          },
        });
      };
      body.querySelectorAll('[data-receive-po]').forEach((b) => {
        b.onclick = async () => {
          try {
            await ctx.api(`/modules/retail/purchase-orders/${b.dataset.receivePo}/receive`, {
              method: 'POST',
              body: JSON.stringify({}),
            });
            ctx.toast('Stock received & moving-average cost updated!', 'success');
            ctx.state.dashboard = null;
            renderRetail(root, ctx);
          } catch (err) {
            ctx.toast(err.message, 'error');
          }
        };
      });
    }
  }

  // =========================================================================
  // 2. WHOLESALE MODULE (Bulk PoS with Packs, Price Breaks, Credit & Quotes)
  // =========================================================================

  function wholesaleUnitPrice(prod, qtyUnits) {
    let price = prod.wholesale_price_cents > 0 ? prod.wholesale_price_cents : prod.unit_price_cents;
    let bestMin = 0;
    for (const br of prod.price_breaks || []) {
      if (qtyUnits >= br.min_qty && br.min_qty >= bestMin && br.unit_price_cents > 0) {
        price = br.unit_price_cents;
        bestMin = br.min_qty;
      }
    }
    return price;
  }

  function nextPriceBreak(prod, qtyUnits) {
    return (prod.price_breaks || [])
      .filter((b) => b.min_qty > qtyUnits && b.unit_price_cents > 0)
      .sort((a, b) => a.min_qty - b.min_qty)[0] || null;
  }

  async function renderWholesale(root, ctx) {
    const [overview, products, contacts] = await Promise.all([
      ctx.api('/modules/wholesale/overview'),
      ctx.api('/products?kind=product'),
      ctx.api('/contacts?kind=customer'),
    ]);
    const tab = modState.tab.wholesale;
    const k = overview.kpis;

    root.innerHTML = `
      <section class="kpi-grid">
        <div class="kpi-card"><span class="kpi-label">Total Wholesale Volume</span><div class="kpi-value num">${ctx.esc(ctx.formatMoney(k.total_wholesale_cents))}</div><span class="kpi-meta">${k.sales_count} bulk order(s)</span></div>
        <div class="kpi-card"><span class="kpi-label">Trade Credit Outstanding</span><div class="kpi-value num" style="color:${k.credit_outstanding_cents > 0 ? 'var(--amber)' : 'var(--emerald)'};">${ctx.esc(ctx.formatMoney(k.credit_outstanding_cents))}</div><span class="kpi-meta">Unpaid / partial trade balances</span></div>
        <div class="kpi-card"><span class="kpi-label">Open Quotations</span><div class="kpi-value num">${k.open_quotations}</div><span class="kpi-meta">Convertible to bulk sales</span></div>
        <div class="kpi-card"><span class="kpi-label">Trade Customers</span><div class="kpi-value num">${contacts.length}</div><span class="kpi-meta">With credit-limit enforcement</span></div>
      </section>

      <div class="toolbar">
        <div class="sub-tabs">
          <button data-wtab="pos" class="${tab === 'pos' ? 'active' : ''}">Bulk PoS</button>
          <button data-wtab="quotes" class="${tab === 'quotes' ? 'active' : ''}">Quotations (${overview.quotations.length})</button>
          <button data-wtab="sales" class="${tab === 'sales' ? 'active' : ''}">Wholesale Sales (${overview.sales.length})</button>
        </div>
      </div>
      <div id="wholesale-body"></div>
    `;

    root.querySelectorAll('[data-wtab]').forEach((b) => {
      b.onclick = () => {
        modState.tab.wholesale = b.dataset.wtab;
        renderWholesale(root, ctx);
      };
    });

    const body = document.getElementById('wholesale-body');
    if (tab === 'pos') {
      const subtotal = modState.wholesaleCart.reduce((a, x) => a + x.unit_price_cents * x.quantity_units, 0);
      body.innerHTML = `
        <div class="pos-layout">
          <div class="card">
            <div class="card-header"><div><h2 class="card-title">Wholesale Catalog</h2><p class="card-subtitle">Sell by packs (cartons/bales) or individual units with automatic price breaks</p></div></div>
            <div class="card-body">
              <div class="pos-grid">
                ${products.length === 0
                  ? `<div class="empty-state" style="grid-column:1/-1;"><h3>No wholesale products yet</h3><p>Add physical products to your catalog to start taking bulk orders and quotations.</p><button type="button" class="btn btn-primary btn-sm" id="wholesale-quick-add-prod">+ Add Product</button></div>`
                  : products.map((p) => {
                  const base = p.wholesale_price_cents > 0 ? p.wholesale_price_cents : p.unit_price_cents;
                  return `
                    <button type="button" class="pos-tile" data-w-add="${ctx.esc(p.id)}" ${p.stock_qty <= 0 ? 'disabled' : ''}>
                      <div class="pos-tile-title">${ctx.esc(p.name)}</div>
                      <div class="pos-tile-price num">${ctx.esc(ctx.formatMoney(base))} <span style="font-size:11px;font-weight:500;color:var(--text-muted);">/ unit</span></div>
                      <div class="pos-tile-meta num">${p.pack_size > 1 ? `1 ${ctx.esc(p.pack_name)} = ${p.pack_size} units · ` : ''}${p.stock_qty} in stock</div>
                      ${p.price_breaks?.length ? `<span class="badge badge-sky" style="align-self:flex-start;">${p.price_breaks.length} price breaks</span>` : ''}
                    </button>`;
                }).join('')}
              </div>
            </div>
          </div>

          <div class="card pos-cart">
            <div class="card-header">
              <h2 class="card-title">Bulk Order</h2>
              ${modState.wholesaleCart.length ? '<button class="btn btn-ghost btn-sm" id="w-clear">Clear</button>' : ''}
            </div>
            <div class="card-body" style="display:flex;flex-direction:column;gap:12px;">
              <div class="form-field">
                <label>Trade Customer</label>
                <select class="select" id="w-customer">
                  <option value="">Walk-in Trade Buyer</option>
                  ${contacts.map((c) => `<option value="${ctx.esc(c.id)}">${ctx.esc(c.name)} ${c.credit_limit_cents > 0 ? `(Limit: ${ctx.esc(ctx.formatMoney(c.credit_limit_cents))}, Owed: ${ctx.esc(ctx.formatMoney(c.outstanding_cents))})` : ''}</option>`).join('')}
                </select>
              </div>
              <div>
                ${modState.wholesaleCart.length === 0
                  ? '<div class="empty-state" style="padding:18px 8px;"><p>Select a product to pick packs/units and preview quantity tier pricing.</p></div>'
                  : modState.wholesaleCart.map((it, idx) => `
                    <div class="cart-line">
                      <div style="min-width:0;flex:1;">
                        <div style="font-weight:600;font-size:13px;">${ctx.esc(it.name)}</div>
                        <div class="num" style="font-size:12px;color:var(--text-muted);">${it.quantity_units} units @ ${ctx.esc(ctx.formatMoney(it.unit_price_cents))} = <strong>${ctx.esc(ctx.formatMoney(it.quantity_units * it.unit_price_cents))}</strong></div>
                      </div>
                      <button class="btn btn-ghost btn-sm" data-w-rem="${idx}">✕</button>
                    </div>`).join('')}
              </div>
              <label class="checkbox-row"><input type="checkbox" id="w-on-credit" /><span>Sell on Trade Credit (enforces customer credit limit)</span></label>
              <div id="w-pay-box"></div>
              <div style="display:flex;gap:8px;">
                <button class="btn btn-secondary" style="flex:1;" id="w-save-quote" ${modState.wholesaleCart.length === 0 ? 'disabled' : ''}>Save Quotation</button>
                <button class="btn btn-primary" style="flex:1.4;" id="w-complete" ${modState.wholesaleCart.length === 0 ? 'disabled' : ''}>Complete · ${ctx.esc(ctx.formatMoney(subtotal))}</button>
              </div>
            </div>
          </div>
        </div>
      `;

      const payBox = document.getElementById('w-pay-box');
      const creditCheck = document.getElementById('w-on-credit');
      const syncPay = () => mountPaymentPicker(payBox, subtotal, ctx, { allowPartial: creditCheck.checked, initialCents: creditCheck.checked ? 0 : subtotal });
      syncPay();
      creditCheck.onchange = syncPay;

      document.getElementById('wholesale-quick-add-prod')?.addEventListener('click', () => ctx.openProductModal(null, 'product'));
      body.querySelectorAll('[data-w-add]').forEach((b) => {
        b.onclick = () => {
          const prod = products.find((p) => p.id === b.dataset.wAdd);
          if (!prod) return;
          ctx.openModal({
            title: `Bulk Quantity · ${prod.name}`,
            bodyHtml: `
              <form id="w-qty-form" class="form-grid">
                <div class="form-field">
                  <label>Order By</label>
                  <select class="select" id="wq-mode">
                    ${prod.pack_size > 1 ? `<option value="packs">${ctx.esc(prod.pack_name)} (${prod.pack_size} units)</option>` : ''}
                    <option value="units">Individual Units</option>
                  </select>
                </div>
                <div class="form-field"><label>Quantity</label><input class="input num" type="number" min="1" id="wq-qty" value="1" required /></div>
                <div class="form-field full"><div class="pipeline-stat num" id="wq-preview" style="font-size:13px;"></div></div>
              </form>
            `,
            footerHtml: `<button class="btn btn-secondary" type="button" id="wq-cancel">Cancel</button><button class="btn btn-primary" type="submit" form="w-qty-form">Add to Order</button>`,
            onMount: () => {
              document.getElementById('wq-cancel').onclick = ctx.closeModal;
              const modeEl = document.getElementById('wq-mode');
              const qtyEl = document.getElementById('wq-qty');
              const prevEl = document.getElementById('wq-preview');
              const updatePreview = () => {
                const rawQty = Math.max(1, parseInt(qtyEl.value || '1', 10));
                const units = modeEl.value === 'packs' ? rawQty * prod.pack_size : rawQty;
                const up = wholesaleUnitPrice(prod, units);
                const nextBr = nextPriceBreak(prod, units);
                prevEl.innerHTML = `Total units: <strong>${units}</strong> (stock: ${prod.stock_qty}) · Unit price: <strong style="color:var(--primary);">${ctx.esc(ctx.formatMoney(up))}</strong> · Line total: <strong>${ctx.esc(ctx.formatMoney(up * units))}</strong>${nextBr ? `<div style="margin-top:4px;color:var(--emerald);">Tip: Order ${nextBr.min_qty}+ units to unlock ${ctx.esc(ctx.formatMoney(nextBr.unit_price_cents))}/unit!</div>` : ''}`;
              };
              updatePreview();
              modeEl.onchange = updatePreview;
              qtyEl.oninput = updatePreview;
              document.getElementById('w-qty-form').onsubmit = (e) => {
                e.preventDefault();
                const rawQty = Math.max(1, parseInt(qtyEl.value || '1', 10));
                const units = modeEl.value === 'packs' ? rawQty * prod.pack_size : rawQty;
                const up = wholesaleUnitPrice(prod, units);
                modState.wholesaleCart.push({
                  product_id: prod.id,
                  name: prod.name,
                  quantity_units: units,
                  pack_size: modeEl.value === 'packs' ? prod.pack_size : 1,
                  pack_name: modeEl.value === 'packs' ? prod.pack_name : '',
                  unit_price_cents: up,
                });
                ctx.closeModal();
                renderWholesale(root, ctx);
              };
            },
          });
        };
      });

      document.getElementById('w-clear')?.addEventListener('click', () => {
        modState.wholesaleCart = [];
        renderWholesale(root, ctx);
      });
      body.querySelectorAll('[data-w-rem]').forEach((b) => {
        b.onclick = () => {
          modState.wholesaleCart.splice(Number(b.dataset.wRem), 1);
          renderWholesale(root, ctx);
        };
      });
      document.getElementById('w-save-quote').onclick = async () => {
        try {
          const q = await ctx.api('/modules/wholesale/quotations', {
            method: 'POST',
            body: JSON.stringify({
              contact_id: document.getElementById('w-customer').value || null,
              items: modState.wholesaleCart,
            }),
          });
          modState.wholesaleCart = [];
          ctx.toast(`Quotation ${q.quote_no} saved (valid 14 days).`, 'success');
          modState.tab.wholesale = 'quotes';
          await renderWholesale(root, ctx);
        } catch (err) {
          ctx.toast(err.message, 'error');
        }
      };
      document.getElementById('w-complete').onclick = async () => {
        try {
          const sale = await ctx.api('/modules/wholesale/sales', {
            method: 'POST',
            body: JSON.stringify({
              contact_id: document.getElementById('w-customer').value || null,
              items: modState.wholesaleCart,
              on_credit: creditCheck.checked,
              payments: readPaymentPicker(payBox, ctx),
            }),
          });
          modState.wholesaleCart = [];
          ctx.state.dashboard = null;
          ctx.toast(`Wholesale order ${sale.sale_code} recorded!`, 'success');
          await renderWholesale(root, ctx);
          openReceiptModal(sale, ctx, 'Wholesale Invoice');
        } catch (err) {
          ctx.toast(err.message, 'error');
        }
      };
    } else if (tab === 'quotes') {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Quote #</th><th>Customer</th><th>Valid Until</th><th>Status</th><th class="text-right">Total</th><th class="text-right">Actions</th></tr></thead>
          <tbody>
            ${overview.quotations.length === 0 ? '<tr><td colspan="6"><div class="empty-state"><p>No quotations saved yet.</p></div></td></tr>' : overview.quotations.map((q) => `
              <tr>
                <td class="num" style="font-weight:700;">${ctx.esc(q.quote_no)}</td>
                <td>${ctx.esc(q.customer_name)}</td>
                <td class="num">${ctx.esc(q.valid_until)}</td>
                <td><span class="badge ${q.status === 'converted' ? 'badge-emerald' : q.status === 'open' ? 'badge-sky' : 'badge-muted'}">${ctx.esc(q.status)}</span></td>
                <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(q.total_cents))}</td>
                <td class="text-right">
                  <div style="display:inline-flex;gap:6px;">
                    <button class="btn btn-secondary btn-sm" data-print-q="${ctx.esc(q.id)}">Print</button>
                    ${q.status === 'open' ? `<button class="btn btn-primary btn-sm" data-conv-q="${ctx.esc(q.id)}">Convert to Sale</button>` : ''}
                  </div>
                </td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;
      body.querySelectorAll('[data-print-q]').forEach((b) => {
        b.onclick = () => {
          const q = overview.quotations.find((x) => x.id === b.dataset.printQ);
          if (q) openReceiptModal(q, ctx, 'Quotation');
        };
      });
      body.querySelectorAll('[data-conv-q]').forEach((b) => {
        b.onclick = () => {
          const q = overview.quotations.find((x) => x.id === b.dataset.convQ);
          if (!q) return;
          ctx.openModal({
            title: `Convert ${q.quote_no} to Sale`,
            bodyHtml: `<div id="conv-pay"></div>`,
            footerHtml: `<button class="btn btn-secondary" id="cq-cancel">Cancel</button><button class="btn btn-primary" id="cq-go">Convert &amp; Record Sale</button>`,
            onMount: () => {
              document.getElementById('cq-cancel').onclick = ctx.closeModal;
              const box = document.getElementById('conv-pay');
              mountPaymentPicker(box, q.total_cents, ctx);
              document.getElementById('cq-go').onclick = async () => {
                try {
                  await ctx.api(`/modules/wholesale/quotations/${q.id}/convert`, {
                    method: 'POST',
                    body: JSON.stringify({ on_credit: false, payments: readPaymentPicker(box, ctx) }),
                  });
                  ctx.toast('Quotation converted to wholesale sale!', 'success');
                  ctx.closeModal();
                  ctx.state.dashboard = null;
                  renderWholesale(root, ctx);
                } catch (err) {
                  ctx.toast(err.message, 'error');
                }
              };
            },
          });
        };
      });
    } else {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Order #</th><th>Date</th><th>Trade Customer</th><th>Payment</th><th class="text-right">Total</th><th class="text-right">Paid</th></tr></thead>
          <tbody>
            ${overview.sales.length === 0 ? '<tr><td colspan="6"><div class="empty-state"><p>No wholesale orders recorded yet.</p></div></td></tr>' : overview.sales.map((s) => `
              <tr>
                <td class="num" style="font-weight:700;">${ctx.esc(s.sale_code)}</td>
                <td class="num">${ctx.esc(s.sale_date)}</td>
                <td>${ctx.esc(s.customer_name)}</td>
                <td><span class="badge ${s.payment_status === 'paid' ? 'badge-emerald' : 'badge-amber'}">${ctx.esc(s.payment_summary)}</span></td>
                <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(s.total_cents))}</td>
                <td class="text-right num">${ctx.esc(ctx.formatMoney(s.amount_paid_cents))}</td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;
    }
  }

  // =========================================================================
  // 3. RESTAURANT MODULE (Menu PoS, Kitchen Board, Open Tabs, Menu Manager)
  // =========================================================================

  async function renderRestaurant(root, ctx) {
    const [overview, users] = await Promise.all([
      ctx.api('/modules/restaurant/overview'),
      ctx.api('/settings/users'),
    ]);
    const tab = modState.tab.restaurant;
    const k = overview.kpis;
    const tables = overview.tables || [];
    const categories = ['All', ...new Set(overview.menu.map((m) => m.category))];

    const openAddTableModal = () => {
      ctx.openModal({
        title: 'Add Dining Table',
        bodyHtml: `
          <form id="table-form" class="form-grid">
            <div class="form-field full"><label>Table Label</label><input class="input" name="label" required placeholder="e.g. Table 1, Patio A, VIP Booth" /></div>
            <div class="form-field"><label>Seats</label><input class="input num" type="number" min="1" name="seats" value="4" required /></div>
            <div class="form-field"><label>Zone / Section</label><input class="input" name="zone" placeholder="e.g. Main Dining, Terrace" /></div>
          </form>`,
        footerHtml: `<button class="btn btn-secondary" type="button" id="tf-cancel">Cancel</button><button class="btn btn-primary" type="submit" form="table-form">Add Table</button>`,
        onMount: () => {
          document.getElementById('tf-cancel').onclick = ctx.closeModal;
          document.getElementById('table-form').onsubmit = async (e) => {
            e.preventDefault();
            const fd = new FormData(e.target);
            try {
              await ctx.api('/modules/restaurant/tables', {
                method: 'POST',
                body: JSON.stringify({
                  label: fd.get('label'),
                  seats: parseInt(fd.get('seats') || '4', 10) || 4,
                  zone: fd.get('zone') || '',
                }),
              });
              ctx.toast('Table added to database.', 'success');
              ctx.closeModal();
              renderRestaurant(root, ctx);
            } catch (err) { ctx.toast(err.message, 'error'); }
          };
        },
      });
    };

    const openAddDishModal = () => {
      ctx.openModal({
        title: 'Add Menu Dish',
        bodyHtml: `
          <form id="dish-form" class="form-grid">
            <div class="form-field full"><label>Dish Name</label><input class="input" name="name" required /></div>
            <div class="form-field"><label>Category</label><input class="input" name="category" required placeholder="e.g. Mains, Drinks, Starters" /></div>
            <div class="form-field"><label>Price (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0" name="price" required /></div>
            <div class="form-field full"><label>Description</label><input class="input" name="description" /></div>
          </form>`,
        footerHtml: `<button class="btn btn-secondary" type="button" id="df-cancel">Cancel</button><button class="btn btn-primary" type="submit" form="dish-form">Add Dish</button>`,
        onMount: () => {
          document.getElementById('df-cancel').onclick = ctx.closeModal;
          document.getElementById('dish-form').onsubmit = async (e) => {
            e.preventDefault();
            const fd = new FormData(e.target);
            try {
              await ctx.api('/modules/restaurant/menu', {
                method: 'POST',
                body: JSON.stringify({
                  name: fd.get('name'),
                  category: fd.get('category'),
                  price_cents: ctx.parseMoneyToCents(fd.get('price')),
                  description: fd.get('description'),
                }),
              });
              ctx.closeModal();
              renderRestaurant(root, ctx);
            } catch (err) { ctx.toast(err.message, 'error'); }
          };
        },
      });
    };

    root.innerHTML = `
      <section class="kpi-grid">
        <div class="kpi-card"><span class="kpi-label">Active Kitchen Orders</span><div class="kpi-value num">${k.active_kitchen}</div><span class="kpi-meta">Received, Preparing &amp; Ready</span></div>
        <div class="kpi-card"><span class="kpi-label">Unpaid Open Tabs</span><div class="kpi-value num" style="color:${k.unpaid_tabs > 0 ? 'var(--amber)' : 'var(--emerald)'};">${ctx.esc(ctx.formatMoney(k.unpaid_tabs_cents))}</div><span class="kpi-meta">${k.unpaid_tabs} table tab(s) open</span></div>
        <div class="kpi-card"><span class="kpi-label">Today's Paid Sales</span><div class="kpi-value num" style="color:var(--emerald);">${ctx.esc(ctx.formatMoney(k.today_sales_cents))}</div><span class="kpi-meta">Settled dining &amp; takeaway</span></div>
        <div class="kpi-card"><span class="kpi-label">Menu &amp; Tables</span><div class="kpi-value num">${overview.menu.filter((m) => m.available).length} / ${overview.menu.length}</div><span class="kpi-meta">${tables.length} dining table(s) configured</span></div>
      </section>

      <div class="toolbar">
        <div class="sub-tabs">
          <button data-ftab="pos" class="${tab === 'pos' ? 'active' : ''}">Menu PoS</button>
          <button data-ftab="kitchen" class="${tab === 'kitchen' ? 'active' : ''}">Kitchen Board &amp; Tabs (${k.active_kitchen + k.unpaid_tabs})</button>
          <button data-ftab="tables" class="${tab === 'tables' ? 'active' : ''}">Tables (${tables.length})</button>
          <button data-ftab="menu" class="${tab === 'menu' ? 'active' : ''}">Menu Manager (${overview.menu.length})</button>
        </div>
        ${tab === 'menu' ? '<button class="btn btn-primary btn-sm" id="add-dish-btn">+ Add Dish</button>' : ''}
        ${tab === 'tables' ? '<button class="btn btn-primary btn-sm" id="add-table-btn">+ Add Table</button>' : ''}
      </div>
      <div id="rest-body"></div>
    `;

    root.querySelectorAll('[data-ftab]').forEach((b) => {
      b.onclick = () => {
        modState.tab.restaurant = b.dataset.ftab;
        renderRestaurant(root, ctx);
      };
    });

    const body = document.getElementById('rest-body');

    if (tab === 'pos') {
      const total = modState.restaurantCart.reduce((a, x) => a + x.unit_price_cents * x.quantity, 0);
      const filteredMenu = overview.menu.filter((m) => modState.restCategory === 'All' || m.category === modState.restCategory);

      body.innerHTML = `
        <div class="pos-layout">
          <div class="card">
            <div class="card-header">
              <div class="filter-group">
                ${categories.map((c) => `<button type="button" class="btn btn-sm ${modState.restCategory === c ? 'btn-primary' : 'btn-secondary'}" data-rcat="${ctx.esc(c)}">${ctx.esc(c)}</button>`).join('')}
              </div>
              <button type="button" class="btn btn-secondary btn-sm" id="pos-add-dish-btn">+ Add Dish</button>
            </div>
            <div class="card-body">
              <div class="pos-grid">
                ${overview.menu.length === 0
                  ? `<div class="empty-state" style="grid-column:1/-1;"><h3>No menu dishes yet</h3><p>Add your restaurant dishes to start taking table and takeaway orders.</p><button type="button" class="btn btn-primary btn-sm" id="empty-add-dish-btn">+ Add First Dish</button></div>`
                  : filteredMenu.map((d) => `
                  <button type="button" class="pos-tile" data-add-dish="${ctx.esc(d.id)}" ${!d.available ? 'disabled' : ''}>
                    <div class="pos-tile-title">${ctx.esc(d.name)}</div>
                    <div class="pos-tile-price num">${ctx.esc(ctx.formatMoney(d.price_cents))}</div>
                    <div class="pos-tile-meta">${ctx.esc(d.category)} ${!d.available ? '· SOLD OUT' : ''}</div>
                  </button>`).join('')}
              </div>
            </div>
          </div>

          <div class="card pos-cart">
            <div class="card-header"><h2 class="card-title">Order Ticket</h2>${modState.restaurantCart.length ? '<button class="btn btn-ghost btn-sm" id="rest-clear">Clear</button>' : ''}</div>
            <div class="card-body" style="display:flex;flex-direction:column;gap:12px;">
              <div class="form-grid" style="gap:8px;">
                <div class="form-field">
                  <div style="display:flex;justify-content:space-between;align-items:center;">
                    <label>Table / Service</label>
                    <button type="button" class="btn btn-ghost btn-sm" id="pos-add-table-btn" style="padding:1px 6px;font-size:11px;">+ Table</button>
                  </div>
                  <select class="select" id="rest-table">
                    <option value="Takeaway">Takeaway</option>
                    ${tables.map((t) => `<option value="${ctx.esc(t.label)}">${ctx.esc(t.label)} (${t.seats} seats${t.open_tab_cents > 0 ? ' · Open Tab' : ''})</option>`).join('')}
                  </select>
                </div>
                <div class="form-field">
                  <label>Waiter / Server</label>
                  <input class="input" id="rest-waiter" list="rest-staff-list" value="${ctx.esc(ctx.state.user?.full_name || '')}" />
                  <datalist id="rest-staff-list">${users.map((u) => `<option value="${ctx.esc(u.full_name)}"></option>`).join('')}</datalist>
                </div>
              </div>
              <div>
                ${modState.restaurantCart.length === 0 ? '<div class="empty-state" style="padding:18px 8px;"><p>Tap dishes to build an order.</p></div>' : modState.restaurantCart.map((it, idx) => `
                  <div class="cart-line">
                    <div style="flex:1;"><div style="font-weight:600;font-size:13px;">${ctx.esc(it.name)}</div><div class="num" style="font-size:12px;color:var(--text-muted);">${ctx.esc(ctx.formatMoney(it.unit_price_cents))} × ${it.quantity}</div></div>
                    <div style="display:flex;gap:4px;"><button class="btn btn-secondary btn-sm" data-rd="${idx}">−</button><button class="btn btn-secondary btn-sm" data-ri="${idx}">+</button></div>
                  </div>`).join('')}
              </div>
              <div id="rest-pay-box"></div>
              <div style="display:flex;gap:8px;">
                <button class="btn btn-secondary" style="flex:1;" id="rest-open-tab" ${modState.restaurantCart.length === 0 ? 'disabled' : ''}>Open Tab (Pay Later)</button>
                <button class="btn btn-primary" style="flex:1;" id="rest-pay-now" ${modState.restaurantCart.length === 0 ? 'disabled' : ''}>Pay Now · ${ctx.esc(ctx.formatMoney(total))}</button>
              </div>
            </div>
          </div>
        </div>
      `;

      const payBox = document.getElementById('rest-pay-box');
      mountPaymentPicker(payBox, total, ctx);
      document.getElementById('pos-add-dish-btn')?.addEventListener('click', openAddDishModal);
      document.getElementById('empty-add-dish-btn')?.addEventListener('click', openAddDishModal);
      document.getElementById('pos-add-table-btn')?.addEventListener('click', openAddTableModal);

      body.querySelectorAll('[data-rcat]').forEach((b) => {
        b.onclick = () => { modState.restCategory = b.dataset.rcat; renderRestaurant(root, ctx); };
      });
      body.querySelectorAll('[data-add-dish]').forEach((b) => {
        b.onclick = () => {
          const d = overview.menu.find((x) => x.id === b.dataset.addDish);
          if (!d) return;
          const ex = modState.restaurantCart.find((x) => x.product_id === d.id);
          if (ex) ex.quantity += 1;
          else modState.restaurantCart.push({ product_id: d.id, name: d.name, variant: '', quantity: 1, unit_price_cents: d.price_cents });
          renderRestaurant(root, ctx);
        };
      });
      document.getElementById('rest-clear')?.addEventListener('click', () => { modState.restaurantCart = []; renderRestaurant(root, ctx); });
      body.querySelectorAll('[data-rd]').forEach((b) => {
        b.onclick = () => {
          const i = Number(b.dataset.rd);
          modState.restaurantCart[i].quantity -= 1;
          if (modState.restaurantCart[i].quantity <= 0) modState.restaurantCart.splice(i, 1);
          renderRestaurant(root, ctx);
        };
      });
      body.querySelectorAll('[data-ri]').forEach((b) => {
        b.onclick = () => { modState.restaurantCart[Number(b.dataset.ri)].quantity += 1; renderRestaurant(root, ctx); };
      });

      const submitOrder = async (payNow) => {
        try {
          const ord = await ctx.api('/modules/restaurant/orders', {
            method: 'POST',
            body: JSON.stringify({
              table_label: document.getElementById('rest-table').value,
              waiter_name: document.getElementById('rest-waiter').value,
              items: modState.restaurantCart,
              pay_now: payNow,
              payments: payNow ? readPaymentPicker(payBox, ctx) : [],
            }),
          });
          modState.restaurantCart = [];
          ctx.state.dashboard = null;
          ctx.toast(`Order ${ord.order_code} sent to kitchen (${payNow ? 'Paid' : 'Open Tab'}).`, 'success');
          modState.tab.restaurant = 'kitchen';
          renderRestaurant(root, ctx);
        } catch (err) {
          ctx.toast(err.message, 'error');
        }
      };
      document.getElementById('rest-open-tab').onclick = () => submitOrder(false);
      document.getElementById('rest-pay-now').onclick = () => submitOrder(true);
    } else if (tab === 'kitchen') {
      const stages = [
        { key: 'received', label: 'Received', next: 'Start Preparing →' },
        { key: 'preparing', label: 'Preparing', next: 'Mark Ready →' },
        { key: 'ready', label: 'Ready to Serve', next: 'Mark Served ✓' },
      ];
      const unpaidTabs = overview.orders.filter((o) => o.payment_status === 'open_tab' && o.order_status !== 'cancelled');

      body.innerHTML = `
        <div class="kanban">
          ${stages.map((st) => {
            const list = overview.orders.filter((o) => o.order_status === st.key);
            return `
              <div class="kanban-col">
                <div class="kanban-col-header"><span>${st.label}</span><span class="badge badge-primary">${list.length}</span></div>
                ${list.length === 0 ? '<div style="font-size:12.5px;color:var(--text-soft);">No orders here.</div>' : list.map((o) => `
                  <div class="task-card">
                    <div style="display:flex;justify-content:space-between;align-items:center;">
                      <strong>${ctx.esc(o.table_label)} · <span class="num">${ctx.esc(o.order_code)}</span></strong>
                      <span class="badge ${o.payment_status === 'paid' ? 'badge-emerald' : 'badge-amber'}">${o.payment_status === 'paid' ? 'Paid' : 'Open Tab'}</span>
                    </div>
                    <div style="font-size:12.5px;color:var(--text-muted);">${o.items.map((i) => `${i.quantity}× ${ctx.esc(i.name)}`).join(', ')}</div>
                    <div class="task-card-footer">
                      <button class="btn btn-primary btn-sm" data-adv-ord="${ctx.esc(o.id)}">${st.next}</button>
                      <button class="btn btn-danger btn-sm" data-can-ord="${ctx.esc(o.id)}">Cancel</button>
                    </div>
                  </div>`).join('')}
              </div>`;
          }).join('')}
        </div>

        <div class="card" style="margin-top:18px;">
          <div class="card-header"><div><h2 class="card-title">Unpaid Open Tabs</h2><p class="card-subtitle">Settle table bills atomically without double-charging</p></div></div>
          <div class="card-body">
            ${unpaidTabs.length === 0 ? '<div class="empty-state"><p>All open tabs are settled.</p></div>' : `
              <div class="stack-list">
                ${unpaidTabs.map((o) => `
                  <div class="list-item">
                    <div class="list-item-main">
                      <div class="list-item-title">${ctx.esc(o.table_label)} · ${ctx.esc(o.order_code)} <span class="badge badge-sky">${ctx.esc(o.order_status)}</span></div>
                      <div class="list-item-sub">${o.items.map((i) => `${i.quantity}× ${ctx.esc(i.name)}`).join(', ')} · Waiter: ${ctx.esc(o.waiter_name)}</div>
                    </div>
                    <strong class="num" style="margin-right:10px;">${ctx.esc(ctx.formatMoney(o.total_cents))}</strong>
                    <button class="btn btn-success btn-sm" data-settle-ord="${ctx.esc(o.id)}">Settle Bill</button>
                  </div>`).join('')}
              </div>`}
          </div>
        </div>
      `;

      body.querySelectorAll('[data-adv-ord]').forEach((b) => {
        b.onclick = async () => {
          try {
            await ctx.api(`/modules/restaurant/orders/${b.dataset.advOrd}/advance`, { method: 'POST' });
            renderRestaurant(root, ctx);
          } catch (err) { ctx.toast(err.message, 'error'); }
        };
      });
      body.querySelectorAll('[data-can-ord]').forEach((b) => {
        b.onclick = async () => {
          if (!confirm('Cancel this order? Paid orders will be automatically refunded.')) return;
          try {
            await ctx.api(`/modules/restaurant/orders/${b.dataset.canOrd}/cancel`, { method: 'POST' });
            ctx.toast('Order cancelled.', 'success');
            ctx.state.dashboard = null;
            renderRestaurant(root, ctx);
          } catch (err) { ctx.toast(err.message, 'error'); }
        };
      });
      body.querySelectorAll('[data-settle-ord]').forEach((b) => {
        b.onclick = () => {
          const ord = overview.orders.find((x) => x.id === b.dataset.settleOrd);
          if (!ord) return;
          ctx.openModal({
            title: `Settle Tab · ${ord.table_label} (${ord.order_code})`,
            bodyHtml: `<div id="tab-pay-box"></div>`,
            footerHtml: `<button class="btn btn-secondary" id="st-cancel">Cancel</button><button class="btn btn-primary" id="st-go">Confirm Payment</button>`,
            onMount: () => {
              document.getElementById('st-cancel').onclick = ctx.closeModal;
              const box = document.getElementById('tab-pay-box');
              mountPaymentPicker(box, ord.total_cents, ctx);
              document.getElementById('st-go').onclick = async () => {
                try {
                  await ctx.api(`/modules/restaurant/orders/${ord.id}/settle`, {
                    method: 'POST',
                    body: JSON.stringify({ payments: readPaymentPicker(box, ctx) }),
                  });
                  ctx.toast('Tab settled!', 'success');
                  ctx.closeModal();
                  ctx.state.dashboard = null;
                  renderRestaurant(root, ctx);
                } catch (err) { ctx.toast(err.message, 'error'); }
              };
            },
          });
        };
      });
    } else if (tab === 'tables') {
      body.innerHTML = tables.length === 0
        ? `<div class="card"><div class="empty-state"><h3>No dining tables configured yet</h3><p>Add your restaurant tables so staff can assign orders and track open table tabs in real time.</p><button class="btn btn-primary btn-sm" id="empty-add-table-btn">+ Add First Table</button></div></div>`
        : `
          <div class="room-grid">
            ${tables.map((t) => `
              <div class="room-card">
                <div style="display:flex;justify-content:space-between;align-items:center;">
                  <strong>${ctx.esc(t.label)}</strong>
                  <span class="badge ${t.open_tab_cents > 0 ? 'badge-amber' : t.active_orders > 0 ? 'badge-sky' : 'badge-emerald'}">${t.open_tab_cents > 0 ? 'Open Tab' : t.active_orders > 0 ? 'Active Order' : 'Available'}</span>
                </div>
                <div style="font-size:13px;color:var(--text-muted);">${ctx.esc(t.zone)} · ${t.seats} seat${t.seats === 1 ? '' : 's'}</div>
                ${t.open_tab_cents > 0 ? `<div class="num" style="font-size:12.5px;font-weight:700;color:var(--amber);">Open tab: ${ctx.esc(ctx.formatMoney(t.open_tab_cents))}</div>` : ''}
                <div style="display:flex;justify-content:flex-end;">
                  <button class="btn btn-danger btn-sm" data-del-table="${ctx.esc(t.id)}">Remove</button>
                </div>
              </div>`).join('')}
          </div>
        `;
      document.getElementById('add-table-btn')?.addEventListener('click', openAddTableModal);
      document.getElementById('empty-add-table-btn')?.addEventListener('click', openAddTableModal);
      body.querySelectorAll('[data-del-table]').forEach((b) => {
        b.onclick = async () => {
          if (!confirm('Remove this table?')) return;
          try {
            await ctx.api(`/modules/restaurant/tables/${b.dataset.delTable}`, { method: 'DELETE' });
            renderRestaurant(root, ctx);
          } catch (err) { ctx.toast(err.message, 'error'); }
        };
      });
    } else {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Dish</th><th>Category</th><th class="text-right">Price</th><th>Availability</th><th class="text-right">Actions</th></tr></thead>
          <tbody>
            ${overview.menu.length === 0
              ? '<tr><td colspan="5"><div class="empty-state"><h3>No menu dishes yet</h3><p>Add dishes to build your restaurant menu.</p></div></td></tr>'
              : overview.menu.map((m) => `
              <tr>
                <td><strong>${ctx.esc(m.name)}</strong><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(m.description)}</div></td>
                <td><span class="badge badge-muted">${ctx.esc(m.category)}</span></td>
                <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(m.price_cents))}</td>
                <td><span class="badge ${m.available ? 'badge-emerald' : 'badge-rose'}">${m.available ? 'Available' : 'Sold Out'}</span></td>
                <td class="text-right">
                  <button class="btn btn-secondary btn-sm" data-tog-dish="${ctx.esc(m.id)}">${m.available ? 'Mark Sold Out' : 'Mark Available'}</button>
                  <button class="btn btn-danger btn-sm" data-del-dish="${ctx.esc(m.id)}">✕</button>
                </td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;
      document.getElementById('add-dish-btn').onclick = openAddDishModal;
      body.querySelectorAll('[data-tog-dish]').forEach((b) => {
        b.onclick = async () => { await ctx.api(`/modules/restaurant/menu/${b.dataset.togDish}/toggle`, { method: 'POST' }); renderRestaurant(root, ctx); };
      });
      body.querySelectorAll('[data-del-dish]').forEach((b) => {
        b.onclick = async () => { await ctx.api(`/modules/restaurant/menu/${b.dataset.delDish}`, { method: 'DELETE' }); renderRestaurant(root, ctx); };
      });
    }
  }

  // =========================================================================
  // 4. HOTEL & LODGING MODULE (Date Availability, Reception, Bookings, Housekeeping)
  // =========================================================================

  async function renderHotel(root, ctx) {
    const overview = await ctx.api('/modules/hotel/overview');
    const tab = modState.tab.hotel;
    const k = overview.kpis;
    if (!modState.availCheckIn) modState.availCheckIn = ctx.todayIso();
    if (!modState.availCheckOut) modState.availCheckOut = ctx.addDaysIso(2);

    root.innerHTML = `
      <section class="kpi-grid">
        <div class="kpi-card"><span class="kpi-label">Occupancy</span><div class="kpi-value num">${k.occupancy_pct}%</div><span class="kpi-meta">${k.occupied_rooms} of ${k.total_rooms} rooms occupied</span></div>
        <div class="kpi-card"><span class="kpi-label">Arrivals Today</span><div class="kpi-value num">${k.arrivals_today}</div><span class="kpi-meta">Scheduled check-ins</span></div>
        <div class="kpi-card"><span class="kpi-label">Departures Today</span><div class="kpi-value num">${k.departures_today}</div><span class="kpi-meta">Scheduled check-outs</span></div>
        <div class="kpi-card"><span class="kpi-label">Housekeeping Queue</span><div class="kpi-value num" style="color:${k.requires_cleaning > 0 ? 'var(--amber)' : 'var(--emerald)'};">${k.requires_cleaning}</div><span class="kpi-meta">Rooms requiring cleaning</span></div>
      </section>

      <div class="toolbar">
        <div class="sub-tabs">
          <button data-htab="reception" class="${tab === 'reception' ? 'active' : ''}">Reception &amp; Availability</button>
          <button data-htab="bookings" class="${tab === 'bookings' ? 'active' : ''}">Bookings (${overview.bookings.length})</button>
          <button data-htab="rooms" class="${tab === 'rooms' ? 'active' : ''}">Rooms &amp; Housekeeping (${overview.rooms.length})</button>
        </div>
        ${tab === 'rooms' ? '<button class="btn btn-primary btn-sm" id="add-room-btn">+ Add Room</button>' : ''}
      </div>
      <div id="hotel-body"></div>
    `;

    root.querySelectorAll('[data-htab]').forEach((b) => {
      b.onclick = () => { modState.tab.hotel = b.dataset.htab; renderHotel(root, ctx); };
    });

    const body = document.getElementById('hotel-body');
    if (tab === 'reception') {
      const avail = await ctx.api(`/modules/hotel/availability?check_in=${encodeURIComponent(modState.availCheckIn)}&check_out=${encodeURIComponent(modState.availCheckOut)}`);
      const nights = Math.max(1, Math.round((new Date(modState.availCheckOut) - new Date(modState.availCheckIn)) / 86400000));

      body.innerHTML = `
        <div class="card">
          <div class="card-header">
            <div><h2 class="card-title">Date-Based Room Availability</h2><p class="card-subtitle">Zero double-booking — checks overlapping reservations for exact stay nights</p></div>
            <div class="filter-group">
              <input class="input" type="date" id="h-cin" value="${ctx.esc(modState.availCheckIn)}" />
              <span>to</span>
              <input class="input" type="date" id="h-cout" value="${ctx.esc(modState.availCheckOut)}" />
              <button class="btn btn-primary btn-sm" id="h-check-btn">Check Dates (${nights} night${nights > 1 ? 's' : ''})</button>
            </div>
          </div>
          <div class="card-body">
            ${overview.rooms.length === 0
              ? '<div class="empty-state"><h3>No hotel rooms configured yet</h3><p>Add your real rooms first so guests can reserve and check in.</p><button type="button" class="btn btn-primary btn-sm" id="h-empty-add-room">+ Add First Room</button></div>'
              : avail.length === 0
              ? '<div class="empty-state"><p>No rooms available for the selected dates.</p></div>'
              : `
              <div class="room-grid">
                ${avail.map((r) => `
                  <div class="room-card">
                    <div style="display:flex;justify-content:space-between;align-items:center;">
                      <strong>Room ${ctx.esc(r.room_number)}</strong>
                      <span class="badge ${r.status === 'available' ? 'badge-emerald' : 'badge-amber'}">${ctx.esc(r.status.replace('_', ' '))}</span>
                    </div>
                    <div style="font-size:13px;color:var(--text-muted);">${ctx.esc(r.room_type)}</div>
                    <div class="num" style="font-weight:700;color:var(--primary);">${ctx.esc(ctx.formatMoney(r.price_per_night_cents))} / night · Total ${ctx.esc(ctx.formatMoney(r.price_per_night_cents * nights))}</div>
                    <button class="btn btn-primary btn-sm" data-book-room="${ctx.esc(r.id)}">Reserve / Check In</button>
                  </div>`).join('')}
              </div>`}
          </div>
        </div>
      `;

      document.getElementById('h-empty-add-room')?.addEventListener('click', () => {
        modState.tab.hotel = 'rooms';
        renderHotel(root, ctx);
      });

      document.getElementById('h-check-btn').onclick = () => {
        modState.availCheckIn = document.getElementById('h-cin').value;
        modState.availCheckOut = document.getElementById('h-cout').value;
        renderHotel(root, ctx);
      };
      body.querySelectorAll('[data-book-room]').forEach((b) => {
        b.onclick = () => {
          const room = avail.find((x) => x.id === b.dataset.bookRoom);
          if (!room) return;
          const totalCents = room.price_per_night_cents * nights;
          ctx.openModal({
            title: `Book Room ${room.room_number} (${room.room_type})`,
            bodyHtml: `
              <form id="h-book-form" class="form-grid">
                <div class="form-field full"><div class="pipeline-stat num">Stay: <strong>${ctx.esc(modState.availCheckIn)} → ${ctx.esc(modState.availCheckOut)}</strong> (${nights} night${nights > 1 ? 's' : ''}) · Total: <strong>${ctx.esc(ctx.formatMoney(totalCents))}</strong></div></div>
                <div class="form-field full"><label>Guest Full Name</label><input class="input" name="guest_name" required /></div>
                <div class="form-field"><label>Guest Phone</label><input class="input" name="guest_phone" /></div>
                <div class="form-field"><label>Guest Email</label><input class="input" type="email" name="guest_email" /></div>
                <div class="form-field full"><label class="checkbox-row"><input type="checkbox" name="check_in_now" ${room.status === 'available' && modState.availCheckIn === ctx.todayIso() ? 'checked' : ''} ${room.status !== 'available' ? 'disabled' : ''} /><span>Check In Immediately (marks room Occupied)</span></label></div>
                <div class="form-field full" id="hb-pay-box"></div>
              </form>
            `,
            footerHtml: `<button class="btn btn-secondary" type="button" id="hb-cancel">Cancel</button><button class="btn btn-primary" type="submit" form="h-book-form">Confirm Booking</button>`,
            onMount: () => {
              document.getElementById('hb-cancel').onclick = ctx.closeModal;
              const box = document.getElementById('hb-pay-box');
              mountPaymentPicker(box, totalCents, ctx, { allowPartial: true, initialCents: totalCents });
              document.getElementById('h-book-form').onsubmit = async (e) => {
                e.preventDefault();
                const fd = new FormData(e.target);
                try {
                  await ctx.api('/modules/hotel/bookings', {
                    method: 'POST',
                    body: JSON.stringify({
                      room_id: room.id,
                      guest_name: fd.get('guest_name'),
                      guest_phone: fd.get('guest_phone'),
                      guest_email: fd.get('guest_email'),
                      check_in_date: modState.availCheckIn,
                      check_out_date: modState.availCheckOut,
                      check_in_now: fd.get('check_in_now') === 'on',
                      payments: readPaymentPicker(box, ctx),
                    }),
                  });
                  ctx.toast('Booking confirmed!', 'success');
                  ctx.closeModal();
                  ctx.state.dashboard = null;
                  modState.tab.hotel = 'bookings';
                  renderHotel(root, ctx);
                } catch (err) { ctx.toast(err.message, 'error'); }
              };
            },
          });
        };
      });
    } else if (tab === 'bookings') {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Booking</th><th>Guest &amp; Room</th><th>Dates</th><th>Status</th><th class="text-right">Total / Balance</th><th class="text-right">Actions</th></tr></thead>
          <tbody>
            ${overview.bookings.length === 0
              ? '<tr><td colspan="6"><div class="empty-state"><h3>No hotel bookings yet</h3><p>Check room availability in Reception to create reservations or walk-in check-ins.</p></div></td></tr>'
              : overview.bookings.map((bk) => `
              <tr>
                <td class="num" style="font-weight:700;">${ctx.esc(bk.booking_code)}</td>
                <td><strong>${ctx.esc(bk.guest_name)}</strong><div style="font-size:12px;color:var(--text-muted);">Room ${ctx.esc(bk.room_number)} · ${ctx.esc(bk.room_type)}</div></td>
                <td class="num">${ctx.esc(bk.check_in_date)} → ${ctx.esc(bk.check_out_date)} (${bk.nights}n)</td>
                <td><span class="badge ${bk.status === 'checked_in' ? 'badge-emerald' : bk.status === 'reserved' ? 'badge-sky' : 'badge-muted'}">${ctx.esc(bk.status.replace('_', ' '))}</span></td>
                <td class="text-right num"><div><strong>${ctx.esc(ctx.formatMoney(bk.total_cents))}</strong></div><div style="font-size:12px;color:${bk.balance_cents > 0 ? 'var(--amber)' : 'var(--emerald)'};">${bk.balance_cents > 0 ? `Bal: ${ctx.esc(ctx.formatMoney(bk.balance_cents))}` : 'Paid in full'}</div></td>
                <td class="text-right">
                  <div style="display:inline-flex;gap:6px;flex-wrap:wrap;justify-content:flex-end;">
                    ${bk.status === 'reserved' ? `<button class="btn btn-primary btn-sm" data-h-ci="${ctx.esc(bk.id)}">Check In</button><button class="btn btn-danger btn-sm" data-h-can="${ctx.esc(bk.id)}">Cancel</button>` : ''}
                    ${bk.status === 'checked_in' ? `<button class="btn btn-success btn-sm" data-h-co="${ctx.esc(bk.id)}">Check Out</button>` : ''}
                  </div>
                </td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;
      body.querySelectorAll('[data-h-ci]').forEach((b) => {
        b.onclick = async () => {
          try {
            await ctx.api(`/modules/hotel/bookings/${b.dataset.hCi}/check-in`, { method: 'POST', body: JSON.stringify({ payments: [] }) });
            ctx.toast('Guest checked in!', 'success');
            renderHotel(root, ctx);
          } catch (err) { ctx.toast(err.message, 'error'); }
        };
      });
      body.querySelectorAll('[data-h-co]').forEach((b) => {
        b.onclick = () => {
          const bk = overview.bookings.find((x) => x.id === b.dataset.hCo);
          if (!bk) return;
          ctx.openModal({
            title: `Check Out · Room ${bk.room_number} (${bk.guest_name})`,
            bodyHtml: bk.balance_cents > 0 ? `<p style="margin-top:0;">Settle remaining balance of <strong class="num">${ctx.esc(ctx.formatMoney(bk.balance_cents))}</strong> to check out and send room to housekeeping.</p><div id="hco-pay"></div>` : `<p>Balance is fully settled. Confirm checkout to send Room ${ctx.esc(bk.room_number)} to Housekeeping.</p>`,
            footerHtml: `<button class="btn btn-secondary" id="hco-cancel">Cancel</button><button class="btn btn-primary" id="hco-go">Confirm Check Out</button>`,
            onMount: () => {
              document.getElementById('hco-cancel').onclick = ctx.closeModal;
              const box = document.getElementById('hco-pay');
              if (box) mountPaymentPicker(box, bk.balance_cents, ctx);
              document.getElementById('hco-go').onclick = async () => {
                try {
                  await ctx.api(`/modules/hotel/bookings/${bk.id}/check-out`, {
                    method: 'POST',
                    body: JSON.stringify({ payments: box ? readPaymentPicker(box, ctx) : [] }),
                  });
                  ctx.toast('Checked out! Room sent to Housekeeping.', 'success');
                  ctx.closeModal();
                  ctx.state.dashboard = null;
                  renderHotel(root, ctx);
                } catch (err) { ctx.toast(err.message, 'error'); }
              };
            },
          });
        };
      });
      body.querySelectorAll('[data-h-can]').forEach((b) => {
        b.onclick = async () => {
          if (!confirm('Cancel this reservation?')) return;
          try {
            await ctx.api(`/modules/hotel/bookings/${b.dataset.hCan}/cancel`, { method: 'POST', body: JSON.stringify({ refund_payments: [] }) });
            ctx.toast('Reservation cancelled.');
            renderHotel(root, ctx);
          } catch (err) { ctx.toast(err.message, 'error'); }
        };
      });
    } else {
      body.innerHTML = overview.rooms.length === 0
        ? '<div class="card"><div class="empty-state"><h3>No rooms registered yet</h3><p>Click <strong>+ Add Room</strong> above to add your rooms and nightly rates.</p></div></div>'
        : `
        <div class="room-grid">
          ${overview.rooms.map((r) => `
            <div class="room-card">
              <div style="display:flex;justify-content:space-between;align-items:center;">
                <strong>Room ${ctx.esc(r.room_number)}</strong>
                <span class="badge ${r.status === 'available' ? 'badge-emerald' : r.status === 'occupied' ? 'badge-primary' : r.status === 'requires_cleaning' ? 'badge-amber' : 'badge-rose'}">${ctx.esc(r.status.replace('_', ' '))}</span>
              </div>
              <div style="font-size:13px;color:var(--text-muted);">${ctx.esc(r.room_type)} · <span class="num">${ctx.esc(ctx.formatMoney(r.price_per_night_cents))}/night</span></div>
              ${r.assigned_cleaner ? `<div style="font-size:12px;">Cleaner: <strong>${ctx.esc(r.assigned_cleaner)}</strong></div>` : ''}
              ${r.status === 'requires_cleaning' ? `<button class="btn btn-success btn-sm" data-mark-clean="${ctx.esc(r.id)}">Mark Room Clean ✓</button>` : ''}
            </div>`).join('')}
        </div>
      `;
      document.getElementById('add-room-btn').onclick = () => {
        ctx.openModal({
          title: 'Register Hotel Room',
          bodyHtml: `
            <form id="room-form" class="form-grid">
              <div class="form-field"><label>Room Number</label><input class="input" name="room_number" required placeholder="204" /></div>
              <div class="form-field"><label>Room Type</label><input class="input" name="room_type" required placeholder="Deluxe King" /></div>
              <div class="form-field full"><label>Nightly Rate (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0" name="price" required /></div>
            </form>`,
          footerHtml: `<button class="btn btn-secondary" type="button" id="rm-cancel">Cancel</button><button class="btn btn-primary" type="submit" form="room-form">Add Room</button>`,
          onMount: () => {
            document.getElementById('rm-cancel').onclick = ctx.closeModal;
            document.getElementById('room-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api('/modules/hotel/rooms', {
                  method: 'POST',
                  body: JSON.stringify({
                    room_number: fd.get('room_number'),
                    room_type: fd.get('room_type'),
                    price_per_night_cents: ctx.parseMoneyToCents(fd.get('price')),
                  }),
                });
                ctx.closeModal();
                renderHotel(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      };
      body.querySelectorAll('[data-mark-clean]').forEach((b) => {
        b.onclick = async () => {
          await ctx.api(`/modules/hotel/rooms/${b.dataset.markClean}/housekeeping`, { method: 'POST', body: JSON.stringify({ status: 'available' }) });
          ctx.toast('Room marked Clean & Available!', 'success');
          renderHotel(root, ctx);
        };
      });
    }
  }

  // =========================================================================
  // 5. SERVICE MODULE (Services PoS, Appointments & Staff Commissions)
  // =========================================================================

  async function renderService(root, ctx) {
    const [overview, services, users] = await Promise.all([
      ctx.api('/modules/service/overview'),
      ctx.api('/products?kind=service'),
      ctx.api('/settings/users'),
    ]);
    const tab = modState.tab.service;
    const k = overview.kpis;

    root.innerHTML = `
      <section class="kpi-grid">
        <div class="kpi-card"><span class="kpi-label">Today's Service Sales</span><div class="kpi-value num">${ctx.esc(ctx.formatMoney(k.today_sales_cents))}</div><span class="kpi-meta">${k.total_sales_count} recorded sale(s)</span></div>
        <div class="kpi-card"><span class="kpi-label">Upcoming Appointments</span><div class="kpi-value num">${k.upcoming_appointments}</div><span class="kpi-meta">Ready to Complete &amp; Charge</span></div>
        <div class="kpi-card"><span class="kpi-label">Pending Staff Commissions</span><div class="kpi-value num" style="color:${k.pending_commissions_cents > 0 ? 'var(--amber)' : 'var(--emerald)'};">${ctx.esc(ctx.formatMoney(k.pending_commissions_cents))}</div><span class="kpi-meta">Auto-calculated from sales</span></div>
        <div class="kpi-card"><span class="kpi-label">Service Menu</span><div class="kpi-value num">${services.length}</div><span class="kpi-meta">Services in catalog</span></div>
      </section>

      <div class="toolbar">
        <div class="sub-tabs">
          <button data-stab="pos" class="${tab === 'pos' ? 'active' : ''}">Services PoS</button>
          <button data-stab="appts" class="${tab === 'appts' ? 'active' : ''}">Appointments (${overview.appointments.length})</button>
          <button data-stab="comms" class="${tab === 'comms' ? 'active' : ''}">Commissions (${overview.commissions.length})</button>
        </div>
        ${tab === 'appts' ? '<button class="btn btn-primary btn-sm" id="add-appt-btn">+ Book Appointment</button>' : ''}
      </div>
      <div id="service-body"></div>
    `;

    root.querySelectorAll('[data-stab]').forEach((b) => {
      b.onclick = () => { modState.tab.service = b.dataset.stab; renderService(root, ctx); };
    });

    const body = document.getElementById('service-body');
    if (tab === 'pos') {
      const total = modState.serviceCart.reduce((a, x) => a + x.unit_price_cents * x.quantity, 0);
      body.innerHTML = `
        <div class="pos-layout">
          <div class="card">
            <div class="card-header">
              <div><h2 class="card-title">Services Catalog</h2><p class="card-subtitle">Tap services performed — add new services anytime</p></div>
              <button type="button" class="btn btn-secondary btn-sm" id="srv-add-service-btn">+ Add Service</button>
            </div>
            <div class="card-body">
              <div class="pos-grid">
                ${services.length === 0
                  ? '<div class="empty-state" style="grid-column:1/-1;"><h3>No services configured yet</h3><p>Add your real services and pricing to start charging clients.</p><button type="button" class="btn btn-primary btn-sm" id="srv-empty-add-btn">+ Add First Service</button></div>'
                  : services.map((s) => `
                  <button type="button" class="pos-tile" data-add-srv="${ctx.esc(s.id)}">
                    <div class="pos-tile-title">${ctx.esc(s.name)}</div>
                    <div class="pos-tile-price num">${ctx.esc(ctx.formatMoney(s.unit_price_cents))}</div>
                    <div class="pos-tile-meta">${ctx.esc(s.category)}</div>
                  </button>`).join('')}
              </div>
            </div>
          </div>

          <div class="card pos-cart">
            <div class="card-header"><h2 class="card-title">Service Charge</h2>${modState.serviceCart.length ? '<button class="btn btn-ghost btn-sm" id="srv-clear">Clear</button>' : ''}</div>
            <div class="card-body" style="display:flex;flex-direction:column;gap:12px;">
              <div class="form-grid" style="gap:8px;">
                <div class="form-field"><label>Client Name</label><input class="input" id="srv-client" placeholder="Walk-in Client" /></div>
                <div class="form-field">
                  <label>Performed By (Staff)</label>
                  <input class="input" id="srv-staff" list="srv-staff-list" value="${ctx.esc(ctx.state.user?.full_name || '')}" required />
                  <datalist id="srv-staff-list">${users.map((u) => `<option value="${ctx.esc(u.full_name)}"></option>`).join('')}</datalist>
                </div>
                <div class="form-field full"><label>Staff Commission Rate (%)</label><input class="input num" type="number" step="0.5" min="0" max="100" id="srv-rate" value="0" /></div>
              </div>
              <div>
                ${modState.serviceCart.length === 0 ? '<div class="empty-state" style="padding:16px 8px;"><p>Select services performed.</p></div>' : modState.serviceCart.map((it, idx) => `
                  <div class="cart-line"><div><strong>${ctx.esc(it.name)}</strong> × ${it.quantity}</div><button class="btn btn-ghost btn-sm" data-srem="${idx}">✕</button></div>`).join('')}
              </div>
              <div id="srv-pay-box"></div>
              <button class="btn btn-primary" id="srv-complete" ${modState.serviceCart.length === 0 ? 'disabled' : ''}>Charge &amp; Log Commission · ${ctx.esc(ctx.formatMoney(total))}</button>
            </div>
          </div>
        </div>
      `;
      const payBox = document.getElementById('srv-pay-box');
      mountPaymentPicker(payBox, total, ctx);
      document.getElementById('srv-add-service-btn')?.addEventListener('click', () => ctx.openProductModal(null, 'service'));
      document.getElementById('srv-empty-add-btn')?.addEventListener('click', () => ctx.openProductModal(null, 'service'));
      body.querySelectorAll('[data-add-srv]').forEach((b) => {
        b.onclick = () => {
          const s = services.find((x) => x.id === b.dataset.addSrv);
          if (!s) return;
          const ex = modState.serviceCart.find((x) => x.product_id === s.id);
          if (ex) ex.quantity += 1;
          else modState.serviceCart.push({ product_id: s.id, name: s.name, variant: '', quantity: 1, unit_price_cents: s.unit_price_cents });
          renderService(root, ctx);
        };
      });
      document.getElementById('srv-clear')?.addEventListener('click', () => { modState.serviceCart = []; renderService(root, ctx); });
      body.querySelectorAll('[data-srem]').forEach((b) => { b.onclick = () => { modState.serviceCart.splice(Number(b.dataset.srem), 1); renderService(root, ctx); }; });
      document.getElementById('srv-complete').onclick = async () => {
        try {
          const sale = await ctx.api('/modules/service/sales', {
            method: 'POST',
            body: JSON.stringify({
              customer_name: document.getElementById('srv-client').value,
              served_by: document.getElementById('srv-staff').value,
              commission_rate: parseFloat(document.getElementById('srv-rate').value || '0') || 0,
              items: modState.serviceCart,
              payments: readPaymentPicker(payBox, ctx),
            }),
          });
          modState.serviceCart = [];
          ctx.state.dashboard = null;
          ctx.toast(`Service sale ${sale.sale_code} & commission logged!`, 'success');
          renderService(root, ctx);
        } catch (err) { ctx.toast(err.message, 'error'); }
      };
    } else if (tab === 'appts') {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>When</th><th>Client</th><th>Service &amp; Staff</th><th>Status</th><th class="text-right">Price</th><th class="text-right">Actions</th></tr></thead>
          <tbody>
            ${overview.appointments.length === 0
              ? '<tr><td colspan="6"><div class="empty-state"><h3>No appointments booked yet</h3><p>Click <strong>+ Book Appointment</strong> to schedule a client visit.</p></div></td></tr>'
              : overview.appointments.map((a) => `
              <tr>
                <td class="num">${ctx.esc(a.scheduled_at)}</td>
                <td><strong>${ctx.esc(a.client_name)}</strong><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(a.client_phone)}</div></td>
                <td><div>${ctx.esc(a.service_name)}</div><div style="font-size:12px;color:var(--text-muted);">Staff: ${ctx.esc(a.staff_name)} (${a.commission_rate}%)</div></td>
                <td><span class="badge ${a.status === 'completed' ? 'badge-emerald' : a.status === 'confirmed' ? 'badge-sky' : a.status === 'pending' ? 'badge-amber' : 'badge-muted'}">${ctx.esc(a.status)}</span></td>
                <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(a.price_cents))}</td>
                <td class="text-right">
                  ${a.status === 'pending' || a.status === 'confirmed' ? `<button class="btn btn-success btn-sm" data-comp-appt="${ctx.esc(a.id)}">Complete &amp; Charge</button> <button class="btn btn-ghost btn-sm" data-ns-appt="${ctx.esc(a.id)}">No-Show</button>` : '—'}
                </td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;
      document.getElementById('add-appt-btn').onclick = () => {
        ctx.openModal({
          title: 'Book Service Appointment',
          bodyHtml: `
            <form id="appt-form" class="form-grid">
              <div class="form-field"><label>Client Name</label><input class="input" name="client_name" required /></div>
              <div class="form-field"><label>Client Phone</label><input class="input" name="client_phone" /></div>
              <div class="form-field full"><label>Service Name</label><input class="input" name="service_name" required placeholder="e.g. Full Servicing / Styling" /></div>
              <div class="form-field"><label>Price (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0" name="price" required /></div>
              <div class="form-field"><label>Date &amp; Time</label><input class="input" name="scheduled_at" value="${ctx.todayIso()} 11:00" required /></div>
              <div class="form-field"><label>Assigned Staff</label><input class="input" name="staff_name" list="appt-staff-list" value="${ctx.esc(ctx.state.user?.full_name || '')}" /><datalist id="appt-staff-list">${users.map((u) => `<option value="${ctx.esc(u.full_name)}"></option>`).join('')}</datalist></div>
              <div class="form-field"><label>Commission (%)</label><input class="input num" type="number" step="0.5" min="0" max="100" name="commission_rate" value="0" /></div>
            </form>`,
          footerHtml: `<button class="btn btn-secondary" type="button" id="ap-cancel">Cancel</button><button class="btn btn-primary" type="submit" form="appt-form">Book</button>`,
          onMount: () => {
            document.getElementById('ap-cancel').onclick = ctx.closeModal;
            document.getElementById('appt-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api('/modules/service/appointments', {
                  method: 'POST',
                  body: JSON.stringify({
                    client_name: fd.get('client_name'),
                    client_phone: fd.get('client_phone'),
                    service_name: fd.get('service_name'),
                    price_cents: ctx.parseMoneyToCents(fd.get('price')),
                    scheduled_at: fd.get('scheduled_at'),
                    staff_name: fd.get('staff_name'),
                    commission_rate: parseFloat(fd.get('commission_rate') || '0') || 0,
                  }),
                });
                ctx.closeModal();
                renderService(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      };
      body.querySelectorAll('[data-comp-appt]').forEach((b) => {
        b.onclick = () => {
          const a = overview.appointments.find((x) => x.id === b.dataset.compAppt);
          if (!a) return;
          ctx.openModal({
            title: `Complete & Charge · ${a.client_name}`,
            bodyHtml: `<p style="margin-top:0;">${ctx.esc(a.service_name)} · Staff: <strong>${ctx.esc(a.staff_name)}</strong></p><div id="ca-pay"></div>`,
            footerHtml: `<button class="btn btn-secondary" id="ca-cancel">Cancel</button><button class="btn btn-primary" id="ca-go">Complete &amp; Charge</button>`,
            onMount: () => {
              document.getElementById('ca-cancel').onclick = ctx.closeModal;
              const box = document.getElementById('ca-pay');
              mountPaymentPicker(box, a.price_cents, ctx);
              document.getElementById('ca-go').onclick = async () => {
                try {
                  await ctx.api(`/modules/service/appointments/${a.id}/complete`, {
                    method: 'POST',
                    body: JSON.stringify({ payments: readPaymentPicker(box, ctx) }),
                  });
                  ctx.toast('Appointment charged & commission recorded!', 'success');
                  ctx.closeModal();
                  ctx.state.dashboard = null;
                  renderService(root, ctx);
                } catch (err) { ctx.toast(err.message, 'error'); }
              };
            },
          });
        };
      });
      body.querySelectorAll('[data-ns-appt]').forEach((b) => {
        b.onclick = async () => {
          await ctx.api(`/modules/service/appointments/${b.dataset.nsAppt}/status`, { method: 'POST', body: JSON.stringify({ status: 'no_show' }) });
          renderService(root, ctx);
        };
      });
    } else {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Staff Member</th><th class="text-right">Sale Amount</th><th class="text-right">Rate</th><th class="text-right">Commission</th><th>Status</th><th class="text-right">Action</th></tr></thead>
          <tbody>
            ${overview.commissions.length === 0
              ? '<tr><td colspan="6"><div class="empty-state"><h3>No staff commissions recorded yet</h3><p>Commissions are logged automatically whenever a service sale has a commission rate.</p></div></td></tr>'
              : overview.commissions.map((c) => `
              <tr>
                <td><strong>${ctx.esc(c.staff_name)}</strong></td>
                <td class="text-right num">${ctx.esc(ctx.formatMoney(c.sale_amount_cents))}</td>
                <td class="text-right num">${c.rate_pct}%</td>
                <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(c.commission_cents))}</td>
                <td><span class="badge ${c.status === 'paid' ? 'badge-emerald' : 'badge-amber'}">${ctx.esc(c.status)}</span></td>
                <td class="text-right">${c.status === 'pending' ? `<button class="btn btn-success btn-sm" data-pay-comm="${ctx.esc(c.id)}">Pay Out (M-Pesa)</button>` : 'Paid'}</td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;
      body.querySelectorAll('[data-pay-comm]').forEach((b) => {
        b.onclick = async () => {
          await ctx.api(`/modules/service/commissions/${b.dataset.payComm}/pay`, { method: 'POST', body: JSON.stringify({ account: 'Mpesa' }) });
          ctx.toast('Commission paid from M-Pesa!', 'success');
          ctx.state.dashboard = null;
          renderService(root, ctx);
        };
      });
    }
  }

  // =========================================================================
  // 6. COURIER & LOGISTICS MODULE (Dispatch, Waybills, COD Collection, Fleet)
  // =========================================================================

  function openWaybillModal(s, ctx) {
    if (window.BizzyDocStudio) {
      window.BizzyDocStudio.openDocumentPrintModal('waybill', s, ctx, {
        title: `Waybill · ${s.tracking_id}`,
      });
      return;
    }
    ctx.openModal({
      title: `Waybill · ${s.tracking_id}`,
      bodyHtml: `
        <div class="waybill-box">
          <div style="display:flex;justify-content:space-between;align-items:center;border-bottom:2px solid #0284c7;padding-bottom:12px;margin-bottom:14px;">
            <div class="invoice-brand-row"><img src="${ctx.esc(ctx.businessLogoSrc())}" alt="${ctx.esc(ctx.state.settings.company_name)}" class="brand-logo ${ctx.hasCustomLogo() ? 'is-custom' : ''}" /><div><h2 style="margin:0;font-size:18px;">${ctx.esc(ctx.state.settings.company_name)}</h2><div style="font-size:12px;color:#475569;">COURIER WAYBILL</div></div></div>
            <div class="num" style="text-align:right;"><div style="font-size:18px;font-weight:800;color:#0284c7;">${ctx.esc(s.tracking_id)}</div><div style="font-size:12px;">${ctx.esc(s.dispatched_at)}</div></div>
          </div>
          <div class="grid-2" style="gap:12px;margin-bottom:14px;font-size:13px;">
            <div><strong>FROM (Sender):</strong><br/>${ctx.esc(s.sender_name)}<br/>${ctx.esc(s.sender_phone)}<br/>Origin: <strong>${ctx.esc(s.origin)}</strong></div>
            <div><strong>TO (Recipient):</strong><br/>${ctx.esc(s.recipient_name)}<br/>${ctx.esc(s.recipient_phone)}<br/>Destination: <strong>${ctx.esc(s.destination)}</strong></div>
          </div>
          <div style="padding:10px;background:#f1f5f9;border-radius:8px;font-size:13px;">
            <strong>Package:</strong> ${ctx.esc(s.package_desc)} · <strong>Fee:</strong> <span class="num">${ctx.esc(ctx.formatMoney(s.fee_cents))}</span> · <strong>Payment:</strong> ${s.payment_status === 'paid' ? 'PREPAID / PAID' : 'PAY ON DELIVERY (COD)'}
            ${s.vehicle_plate ? ` · <strong>Vehicle:</strong> ${ctx.esc(s.vehicle_plate)}` : ''}
          </div>
        </div>
      `,
      footerHtml: `<button class="btn btn-secondary" id="wb-close">Close</button><button class="btn btn-primary" id="wb-print">Print Waybill</button>`,
      onMount: () => {
        document.getElementById('wb-close').onclick = ctx.closeModal;
        document.getElementById('wb-print').onclick = () => window.print();
      },
    });
  }

  async function renderCourier(root, ctx) {
    const overview = await ctx.api('/modules/courier/overview');
    const tab = modState.tab.courier;
    const k = overview.kpis;

    root.innerHTML = `
      <section class="kpi-grid">
        <div class="kpi-card"><span class="kpi-label">Parcels On the Road</span><div class="kpi-value num">${k.on_road}</div><span class="kpi-meta">Dispatched &amp; in transit</span></div>
        <div class="kpi-card"><span class="kpi-label">Delivered</span><div class="kpi-value num" style="color:var(--emerald);">${k.delivered}</div><span class="kpi-meta">Completed deliveries</span></div>
        <div class="kpi-card"><span class="kpi-label">COD Pending Collection</span><div class="kpi-value num" style="color:${k.cod_pending_cents > 0 ? 'var(--amber)' : 'var(--emerald)'};">${ctx.esc(ctx.formatMoney(k.cod_pending_cents))}</div><span class="kpi-meta">Pay-on-delivery fees</span></div>
        <div class="kpi-card"><span class="kpi-label">Active Fleet</span><div class="kpi-value num">${k.active_vehicles}</div><span class="kpi-meta">Vehicles &amp; riders ready</span></div>
      </section>

      <div class="toolbar">
        <div class="sub-tabs">
          <button data-ctab="dispatch" class="${tab === 'dispatch' ? 'active' : ''}">Dispatch Parcel</button>
          <button data-ctab="deliveries" class="${tab === 'deliveries' ? 'active' : ''}">Deliveries (${overview.shipments.length})</button>
          <button data-ctab="fleet" class="${tab === 'fleet' ? 'active' : ''}">Fleet (${overview.vehicles.length})</button>
        </div>
        ${tab === 'fleet' ? '<button class="btn btn-primary btn-sm" id="add-veh-btn">+ Add Vehicle</button>' : ''}
      </div>
      <div id="courier-body"></div>
    `;

    root.querySelectorAll('[data-ctab]').forEach((b) => {
      b.onclick = () => { modState.tab.courier = b.dataset.ctab; renderCourier(root, ctx); };
    });

    const body = document.getElementById('courier-body');
    if (tab === 'dispatch') {
      body.innerHTML = `
        <div class="card"><div class="card-header"><div><h2 class="card-title">Book &amp; Dispatch New Parcel</h2><p class="card-subtitle">Generates BZY-COU tracking ID &amp; printable waybill</p></div></div>
        <div class="card-body">
          <form id="dispatch-form" class="form-grid">
            <div class="form-field"><label>Sender Name</label><input class="input" name="sender_name" required /></div>
            <div class="form-field"><label>Sender Phone</label><input class="input" name="sender_phone" /></div>
            <div class="form-field"><label>Recipient Name</label><input class="input" name="recipient_name" required /></div>
            <div class="form-field"><label>Recipient Phone</label><input class="input" name="recipient_phone" /></div>
            <div class="form-field"><label>Origin</label><input class="input" name="origin" required placeholder="e.g. Nairobi CBD" /></div>
            <div class="form-field"><label>Destination</label><input class="input" name="destination" required placeholder="e.g. Westlands" /></div>
            <div class="form-field full"><label>Package Description</label><input class="input" name="package_desc" required placeholder="e.g. Sealed electronics box (3kg)" /></div>
            <div class="form-field"><label>Delivery Fee (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0.01" name="fee" id="cou-fee" value="" placeholder="0.00" required /></div>
            <div class="form-field"><label>Payment Terms</label><select class="select" name="payment_mode" id="cou-pmode"><option value="prepaid">Prepaid Now</option><option value="pay_on_delivery">Pay on Delivery (COD)</option></select></div>
            <div class="form-field full"><label>Assign Vehicle / Rider (optional)</label><select class="select" name="vehicle_id"><option value="">Unassigned (Dispatch Queue)</option>${overview.vehicles.filter((v) => v.status === 'active').map((v) => `<option value="${ctx.esc(v.id)}">${ctx.esc(v.plate_number)} — ${ctx.esc(v.driver_name)} (${ctx.esc(v.vehicle_type)})</option>`).join('')}</select></div>
            <div class="form-field full" id="cou-pay-box"></div>
            <div class="form-field full"><button class="btn btn-primary" type="submit">Dispatch Parcel &amp; Generate Waybill</button></div>
          </form>
        </div></div>
      `;
      const payBox = document.getElementById('cou-pay-box');
      const feeEl = document.getElementById('cou-fee');
      const modeEl = document.getElementById('cou-pmode');
      const syncPay = () => {
        if (modeEl.value === 'prepaid') {
          payBox.style.display = 'block';
          mountPaymentPicker(payBox, ctx.parseMoneyToCents(feeEl.value), ctx);
        } else {
          payBox.style.display = 'none';
          payBox.innerHTML = '';
        }
      };
      syncPay();
      feeEl.oninput = syncPay;
      modeEl.onchange = syncPay;

      document.getElementById('dispatch-form').onsubmit = async (e) => {
        e.preventDefault();
        const fd = new FormData(e.target);
        const pmode = fd.get('payment_mode');
        try {
          const sh = await ctx.api('/modules/courier/shipments', {
            method: 'POST',
            body: JSON.stringify({
              sender_name: fd.get('sender_name'),
              sender_phone: fd.get('sender_phone'),
              recipient_name: fd.get('recipient_name'),
              recipient_phone: fd.get('recipient_phone'),
              origin: fd.get('origin'),
              destination: fd.get('destination'),
              package_desc: fd.get('package_desc'),
              fee_cents: ctx.parseMoneyToCents(fd.get('fee')),
              payment_mode: pmode,
              payments: pmode === 'prepaid' ? readPaymentPicker(payBox, ctx) : [],
              vehicle_id: fd.get('vehicle_id') || null,
            }),
          });
          ctx.toast(`Parcel ${sh.tracking_id} dispatched!`, 'success');
          ctx.state.dashboard = null;
          modState.tab.courier = 'deliveries';
          await renderCourier(root, ctx);
          openWaybillModal(sh, ctx);
        } catch (err) { ctx.toast(err.message, 'error'); }
      };
    } else if (tab === 'deliveries') {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Tracking ID</th><th>Route &amp; Package</th><th>Vehicle</th><th>Status</th><th class="text-right">Fee</th><th class="text-right">Actions</th></tr></thead>
          <tbody>
            ${overview.shipments.length === 0
              ? '<tr><td colspan="6"><div class="empty-state"><h3>No parcel shipments yet</h3><p>Dispatch a parcel to generate a tracking ID and printable waybill.</p></div></td></tr>'
              : overview.shipments.map((s) => `
              <tr>
                <td class="num" style="font-weight:700;">${ctx.esc(s.tracking_id)}<div style="font-size:11.5px;color:var(--text-muted);">${ctx.esc(s.dispatched_at)}</div></td>
                <td><strong>${ctx.esc(s.origin)} → ${ctx.esc(s.destination)}</strong><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(s.package_desc)} · To: ${ctx.esc(s.recipient_name)}</div></td>
                <td>${s.vehicle_plate ? `<span class="badge badge-primary">${ctx.esc(s.vehicle_plate)}</span>` : '<span style="color:var(--text-soft);">Unassigned</span>'}</td>
                <td>
                  <span class="badge ${s.delivery_status === 'delivered' ? 'badge-emerald' : s.delivery_status === 'returned' ? 'badge-rose' : 'badge-sky'}">${ctx.esc(s.delivery_status.replace('_', ' '))}</span>
                  <span class="badge ${s.payment_status === 'paid' ? 'badge-emerald' : 'badge-amber'}">${s.payment_status === 'paid' ? 'Paid' : 'COD'}</span>
                </td>
                <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(s.fee_cents))}</td>
                <td class="text-right">
                  <div style="display:inline-flex;gap:5px;flex-wrap:wrap;justify-content:flex-end;">
                    <button class="btn btn-secondary btn-sm" data-wb="${ctx.esc(s.id)}">Waybill</button>
                    ${s.delivery_status === 'dispatched' ? `<button class="btn btn-secondary btn-sm" data-tr="${ctx.esc(s.id)}">In Transit</button>` : ''}
                    ${s.delivery_status === 'dispatched' || s.delivery_status === 'in_transit' ? `<button class="btn btn-success btn-sm" data-deliv="${ctx.esc(s.id)}">${s.payment_status === 'pending' ? 'Deliver & Collect COD' : 'Mark Delivered'}</button><button class="btn btn-danger btn-sm" data-ret-sh="${ctx.esc(s.id)}">Return</button>` : ''}
                  </div>
                </td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;
      body.querySelectorAll('[data-wb]').forEach((b) => {
        b.onclick = () => { const s = overview.shipments.find((x) => x.id === b.dataset.wb); if (s) openWaybillModal(s, ctx); };
      });
      body.querySelectorAll('[data-tr]').forEach((b) => {
        b.onclick = async () => {
          const veh = overview.vehicles.find((v) => v.status === 'active');
          await ctx.api(`/modules/courier/shipments/${b.dataset.tr}/transit`, { method: 'POST', body: JSON.stringify({ vehicle_id: veh?.id || null }) });
          renderCourier(root, ctx);
        };
      });
      body.querySelectorAll('[data-deliv]').forEach((b) => {
        b.onclick = () => {
          const sh = overview.shipments.find((x) => x.id === b.dataset.deliv);
          if (!sh) return;
          if (sh.payment_status === 'paid') {
            ctx.api(`/modules/courier/shipments/${sh.id}/deliver`, { method: 'POST', body: JSON.stringify({ payments: [] }) })
              .then(() => { ctx.toast('Marked delivered!', 'success'); renderCourier(root, ctx); })
              .catch((err) => ctx.toast(err.message, 'error'));
            return;
          }
          ctx.openModal({
            title: `Collect COD & Deliver · ${sh.tracking_id}`,
            bodyHtml: `<div id="cod-pay"></div>`,
            footerHtml: `<button class="btn btn-secondary" id="cod-cancel">Cancel</button><button class="btn btn-primary" id="cod-go">Collect &amp; Deliver</button>`,
            onMount: () => {
              document.getElementById('cod-cancel').onclick = ctx.closeModal;
              const box = document.getElementById('cod-pay');
              mountPaymentPicker(box, sh.fee_cents, ctx);
              document.getElementById('cod-go').onclick = async () => {
                try {
                  await ctx.api(`/modules/courier/shipments/${sh.id}/deliver`, { method: 'POST', body: JSON.stringify({ payments: readPaymentPicker(box, ctx) }) });
                  ctx.toast('COD payment collected & parcel delivered!', 'success');
                  ctx.closeModal();
                  ctx.state.dashboard = null;
                  renderCourier(root, ctx);
                } catch (err) { ctx.toast(err.message, 'error'); }
              };
            },
          });
        };
      });
      body.querySelectorAll('[data-ret-sh]').forEach((b) => {
        b.onclick = async () => {
          const reason = prompt('Enter return-to-sender reason:');
          if (!reason) return;
          try {
            await ctx.api(`/modules/courier/shipments/${b.dataset.retSh}/return`, { method: 'POST', body: JSON.stringify({ reason }) });
            ctx.toast('Parcel marked returned.');
            renderCourier(root, ctx);
          } catch (err) { ctx.toast(err.message, 'error'); }
        };
      });
    } else {
      body.innerHTML = overview.vehicles.length === 0
        ? '<div class="card"><div class="empty-state"><h3>No fleet vehicles or riders registered yet</h3><p>Click <strong>+ Add Vehicle</strong> above to register your real delivery fleet.</p></div></div>'
        : `
        <div class="room-grid">
          ${overview.vehicles.map((v) => `
            <div class="room-card">
              <div style="display:flex;justify-content:space-between;"><strong>${ctx.esc(v.plate_number)}</strong><span class="badge badge-emerald">${ctx.esc(v.status)}</span></div>
              <div style="font-size:13px;color:var(--text-muted);">${ctx.esc(v.vehicle_type)} · Driver: <strong>${ctx.esc(v.driver_name)}</strong></div>
              <div class="num" style="font-size:12.5px;color:var(--primary);font-weight:700;">${v.active_parcels} active parcel(s) on board</div>
            </div>`).join('')}
        </div>
      `;
      document.getElementById('add-veh-btn').onclick = () => {
        ctx.openModal({
          title: 'Add Fleet Vehicle',
          bodyHtml: `
            <form id="veh-form" class="form-grid">
              <div class="form-field"><label>Plate Number</label><input class="input" name="plate_number" required placeholder="KDK 102C" /></div>
              <div class="form-field"><label>Vehicle Type</label><input class="input" name="vehicle_type" value="Delivery Van" /></div>
              <div class="form-field"><label>Driver Name</label><input class="input" name="driver_name" required /></div>
              <div class="form-field"><label>Driver Phone</label><input class="input" name="driver_phone" /></div>
            </form>`,
          footerHtml: `<button class="btn btn-secondary" type="button" id="vf-cancel">Cancel</button><button class="btn btn-primary" type="submit" form="veh-form">Add Vehicle</button>`,
          onMount: () => {
            document.getElementById('vf-cancel').onclick = ctx.closeModal;
            document.getElementById('veh-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api('/modules/courier/vehicles', { method: 'POST', body: JSON.stringify(Object.fromEntries(fd.entries())) });
                ctx.closeModal();
                renderCourier(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      };
    }
  }

  // =========================================================================
  // 7. REAL ESTATE MODULE (Properties, Units, Leases, Rent Collection, Arrears)
  // =========================================================================

  async function renderRealEstate(root, ctx) {
    const overview = await ctx.api('/modules/real_estate/overview');
    const tab = modState.tab.real_estate;
    const k = overview.kpis;
    const vacantUnits = overview.properties.flatMap((p) => p.units.filter((u) => u.is_available).map((u) => ({ ...u, property_name: p.name })));

    root.innerHTML = `
      <section class="kpi-grid">
        <div class="kpi-card"><span class="kpi-label">Properties &amp; Units</span><div class="kpi-value num">${k.total_units - k.vacant_units} / ${k.total_units}</div><span class="kpi-meta">${k.vacant_units} vacant across ${k.total_properties} building(s)</span></div>
        <div class="kpi-card"><span class="kpi-label">Active Leases</span><div class="kpi-value num">${k.active_leases}</div><span class="kpi-meta">${k.overdue_leases} overdue for rent</span></div>
        <div class="kpi-card"><span class="kpi-label">Total Rent Arrears</span><div class="kpi-value num" style="color:${k.total_arrears_cents > 0 ? 'var(--rose)' : 'var(--emerald)'};">${ctx.esc(ctx.formatMoney(k.total_arrears_cents))}</div><span class="kpi-meta">Uncollected rent due</span></div>
        <div class="kpi-card"><span class="kpi-label">Security Deposits Held</span><div class="kpi-value num">${ctx.esc(ctx.formatMoney(k.deposits_held_cents))}</div><span class="kpi-meta">Active tenant deposits</span></div>
      </section>

      <div class="toolbar">
        <div class="sub-tabs">
          <button data-retab="leases" class="${tab === 'leases' ? 'active' : ''}">Leases &amp; Rent (${overview.leases.length})</button>
          <button data-retab="props" class="${tab === 'props' ? 'active' : ''}">Properties &amp; Units (${overview.properties.length})</button>
        </div>
        ${tab === 'leases' ? `<button class="btn btn-primary btn-sm" id="new-lease-btn" ${vacantUnits.length === 0 ? 'disabled' : ''}>+ New Unit Lease</button>` : '<button class="btn btn-primary btn-sm" id="new-prop-btn">+ Add Property</button>'}
      </div>
      <div id="re-body"></div>
    `;

    root.querySelectorAll('[data-retab]').forEach((b) => {
      b.onclick = () => { modState.tab.real_estate = b.dataset.retab; renderRealEstate(root, ctx); };
    });

    const body = document.getElementById('re-body');
    if (tab === 'leases') {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Property &amp; Unit</th><th>Tenant</th><th>Paid Until / Status</th><th class="text-right">Monthly Rent</th><th class="text-right">Arrears</th><th class="text-right">Actions</th></tr></thead>
          <tbody>
            ${overview.leases.length === 0 ? '<tr><td colspan="6"><div class="empty-state"><p>No leases yet. Add a property unit and activate a lease.</p></div></td></tr>' : overview.leases.map((l) => `
              <tr>
                <td><strong>${ctx.esc(l.property_name)} · Unit ${ctx.esc(l.unit_number)}</strong><div class="num" style="font-size:12px;color:var(--text-muted);">${ctx.esc(l.start_date)} → ${ctx.esc(l.end_date)}</div></td>
                <td><strong>${ctx.esc(l.tenant_name)}</strong><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(l.tenant_phone)}</div></td>
                <td class="num">
                  <div>Paid until: <strong>${ctx.esc(l.paid_until)}</strong></div>
                  <div style="margin-top:3px;">
                    ${l.status === 'terminated' ? '<span class="badge badge-muted">Terminated</span>' : l.is_overdue ? '<span class="badge badge-rose">OVERDUE</span>' : '<span class="badge badge-emerald">Current</span>'}
                    ${l.is_expired ? '<span class="badge badge-amber">EXPIRED</span>' : ''}
                  </div>
                </td>
                <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(l.monthly_rent_cents))}</td>
                <td class="text-right num" style="font-weight:700;color:${l.arrears_cents > 0 ? 'var(--rose)' : 'var(--emerald)'};">${ctx.esc(ctx.formatMoney(l.arrears_cents))}</td>
                <td class="text-right">
                  ${l.status === 'active' ? `<button class="btn btn-success btn-sm" data-rent="${ctx.esc(l.id)}">Collect Rent</button> <button class="btn btn-danger btn-sm" data-term="${ctx.esc(l.id)}">Terminate</button>` : 'Closed'}
                </td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;

      document.getElementById('new-lease-btn')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Activate New Unit Lease',
          bodyHtml: `
            <form id="lease-form" class="form-grid">
              <div class="form-field full"><label>Vacant Unit</label><select class="select" name="unit_id" id="ls-unit" required>${vacantUnits.map((u) => `<option value="${ctx.esc(u.id)}" data-rent="${u.monthly_rent_cents}">${ctx.esc(u.property_name)} · Unit ${ctx.esc(u.unit_number)} (${ctx.esc(u.unit_type)}) — ${ctx.esc(ctx.formatMoney(u.monthly_rent_cents))}/mo</option>`).join('')}</select></div>
              <div class="form-field"><label>Tenant Full Name</label><input class="input" name="tenant_name" required /></div>
              <div class="form-field"><label>Tenant Phone</label><input class="input" name="tenant_phone" /></div>
              <div class="form-field"><label>Monthly Rent (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" name="monthly_rent" id="ls-rent" value="${vacantUnits[0] ? ctx.centsToInput(vacantUnits[0].monthly_rent_cents) : '0.00'}" required /></div>
              <div class="form-field"><label>Security Deposit (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" name="deposit" id="ls-dep" value="${vacantUnits[0] ? ctx.centsToInput(vacantUnits[0].monthly_rent_cents) : '0.00'}" /></div>
              <div class="form-field"><label>Start Date</label><input class="input" type="date" name="start_date" value="${ctx.todayIso()}" required /></div>
              <div class="form-field"><label>End Date</label><input class="input" type="date" name="end_date" value="${ctx.addDaysIso(365)}" required /></div>
              <div class="form-field full" id="ls-dep-pay"></div>
            </form>`,
          footerHtml: `<button class="btn btn-secondary" type="button" id="ls-cancel">Cancel</button><button class="btn btn-primary" type="submit" form="lease-form">Activate Lease</button>`,
          onMount: () => {
            document.getElementById('ls-cancel').onclick = ctx.closeModal;
            const depBox = document.getElementById('ls-dep-pay');
            const depEl = document.getElementById('ls-dep');
            const syncDep = () => mountPaymentPicker(depBox, ctx.parseMoneyToCents(depEl.value), ctx, { allowPartial: true, initialCents: ctx.parseMoneyToCents(depEl.value) });
            syncDep();
            depEl.oninput = syncDep;
            document.getElementById('ls-unit').onchange = (e) => {
              const rent = Number(e.target.options[e.target.selectedIndex].dataset.rent || 0);
              document.getElementById('ls-rent').value = ctx.centsToInput(rent);
              depEl.value = ctx.centsToInput(rent);
              syncDep();
            };
            document.getElementById('lease-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api('/modules/real_estate/leases', {
                  method: 'POST',
                  body: JSON.stringify({
                    unit_id: fd.get('unit_id'),
                    tenant_name: fd.get('tenant_name'),
                    tenant_phone: fd.get('tenant_phone'),
                    monthly_rent_cents: ctx.parseMoneyToCents(fd.get('monthly_rent')),
                    deposit_cents: ctx.parseMoneyToCents(fd.get('deposit')),
                    deposit_payments: readPaymentPicker(depBox, ctx),
                    start_date: fd.get('start_date'),
                    end_date: fd.get('end_date'),
                  }),
                });
                ctx.toast('Lease activated & unit marked occupied!', 'success');
                ctx.closeModal();
                ctx.state.dashboard = null;
                renderRealEstate(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });

      body.querySelectorAll('[data-rent]').forEach((b) => {
        b.onclick = () => {
          const l = overview.leases.find((x) => x.id === b.dataset.rent);
          if (!l) return;
          const defaultAmt = l.arrears_cents > 0 ? l.arrears_cents : l.monthly_rent_cents;
          ctx.openModal({
            title: `Collect Rent · ${l.property_name} Unit ${l.unit_number}`,
            bodyHtml: `
              <div class="pipeline-stat num" style="margin-bottom:12px;">Tenant: <strong>${ctx.esc(l.tenant_name)}</strong> · Paid until: <strong>${ctx.esc(l.paid_until)}</strong> · Monthly: <strong>${ctx.esc(ctx.formatMoney(l.monthly_rent_cents))}</strong></div>
              <div class="form-field" style="margin-bottom:12px;"><label>Rent Amount Collected (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0.01" id="rc-amt" value="${ctx.centsToInput(defaultAmt)}" /></div>
              <div id="rc-pay-box"></div>`,
            footerHtml: `<button class="btn btn-secondary" id="rc-cancel">Cancel</button><button class="btn btn-primary" id="rc-go">Record Rent Payment</button>`,
            onMount: () => {
              document.getElementById('rc-cancel').onclick = ctx.closeModal;
              const amtEl = document.getElementById('rc-amt');
              const box = document.getElementById('rc-pay-box');
              const sync = () => mountPaymentPicker(box, ctx.parseMoneyToCents(amtEl.value), ctx);
              sync();
              amtEl.oninput = sync;
              document.getElementById('rc-go').onclick = async () => {
                try {
                  const updated = await ctx.api(`/modules/real_estate/leases/${l.id}/collect-rent`, {
                    method: 'POST',
                    body: JSON.stringify({ amount_cents: ctx.parseMoneyToCents(amtEl.value), payments: readPaymentPicker(box, ctx) }),
                  });
                  ctx.toast(`Rent collected! Paid until ${updated.paid_until}.`, 'success');
                  ctx.closeModal();
                  ctx.state.dashboard = null;
                  renderRealEstate(root, ctx);
                } catch (err) { ctx.toast(err.message, 'error'); }
              };
            },
          });
        };
      });

      body.querySelectorAll('[data-term]').forEach((b) => {
        b.onclick = () => {
          const l = overview.leases.find((x) => x.id === b.dataset.term);
          if (!l) return;
          ctx.openModal({
            title: `Terminate Lease · Unit ${l.unit_number}`,
            bodyHtml: `<p style="margin-top:0;">Deposit held: <strong class="num">${ctx.esc(ctx.formatMoney(l.deposit_paid_cents))}</strong>. Enter amount to refund to tenant (any unrefunded portion is retained).</p><div id="term-pay"></div>`,
            footerHtml: `<button class="btn btn-secondary" id="tm-cancel">Cancel</button><button class="btn btn-danger" id="tm-go">Terminate &amp; Free Unit</button>`,
            onMount: () => {
              document.getElementById('tm-cancel').onclick = ctx.closeModal;
              const box = document.getElementById('term-pay');
              mountPaymentPicker(box, l.deposit_paid_cents, ctx, { allowPartial: true, initialCents: l.deposit_paid_cents });
              document.getElementById('tm-go').onclick = async () => {
                try {
                  await ctx.api(`/modules/real_estate/leases/${l.id}/terminate`, {
                    method: 'POST',
                    body: JSON.stringify({ refund_payments: readPaymentPicker(box, ctx) }),
                  });
                  ctx.toast('Lease terminated and unit marked vacant!', 'success');
                  ctx.closeModal();
                  ctx.state.dashboard = null;
                  renderRealEstate(root, ctx);
                } catch (err) { ctx.toast(err.message, 'error'); }
              };
            },
          });
        };
      });
    } else {
      body.innerHTML = overview.properties.length === 0
        ? '<div class="card"><div class="empty-state"><h3>No properties registered yet</h3><p>Click <strong>+ Add Property</strong> above to add buildings and rental units.</p></div></div>'
        : overview.properties.map((p) => `
        <div class="card" style="margin-bottom:16px;">
          <div class="card-header">
            <div><h2 class="card-title">${ctx.esc(p.name)} <span class="badge badge-sky">${ctx.esc(p.property_type)}</span></h2><p class="card-subtitle">${ctx.esc(p.location)} · ${p.vacant_units} vacant of ${p.total_units} units ${p.from_rent_cents > 0 ? `· From ${ctx.esc(ctx.formatMoney(p.from_rent_cents))}/mo` : ''}</p></div>
            <button class="btn btn-secondary btn-sm" data-add-unit="${ctx.esc(p.id)}">+ Add Unit</button>
          </div>
          <div class="card-body">
            ${p.units.length === 0
              ? '<div class="empty-state" style="padding:18px 8px;"><p>No units added to this property yet. Click <strong>+ Add Unit</strong> to add rental units.</p></div>'
              : `<div class="room-grid">
              ${p.units.map((u) => `
                <div class="room-card">
                  <div style="display:flex;justify-content:space-between;"><strong>Unit ${ctx.esc(u.unit_number)}</strong><span class="badge ${u.is_available ? 'badge-emerald' : 'badge-primary'}">${u.is_available ? 'Vacant' : 'Leased'}</span></div>
                  <div style="font-size:12.5px;color:var(--text-muted);">${ctx.esc(u.unit_type)} · ${ctx.esc(u.floor)}</div>
                  <div class="num" style="font-weight:700;color:var(--primary);">${ctx.esc(ctx.formatMoney(u.monthly_rent_cents))} / mo</div>
                </div>`).join('')}
            </div>`}
          </div>
        </div>
      `).join('');

      document.getElementById('new-prop-btn').onclick = () => {
        ctx.openModal({
          title: 'Register Property / Building',
          bodyHtml: `<form id="prop-form" class="form-grid"><div class="form-field full"><label>Property Name</label><input class="input" name="name" required /></div><div class="form-field"><label>Type</label><select class="select" name="property_type"><option>Rental Building</option><option>Commercial Space</option><option>Single Unit</option></select></div><div class="form-field"><label>Location</label><input class="input" name="location" /></div></form>`,
          footerHtml: `<button class="btn btn-secondary" type="button" id="pf-cancel">Cancel</button><button class="btn btn-primary" type="submit" form="prop-form">Save Property</button>`,
          onMount: () => {
            document.getElementById('pf-cancel').onclick = ctx.closeModal;
            document.getElementById('prop-form').onsubmit = async (e) => {
              e.preventDefault();
              await ctx.api('/modules/real_estate/properties', { method: 'POST', body: JSON.stringify(Object.fromEntries(new FormData(e.target).entries())) });
              ctx.closeModal();
              renderRealEstate(root, ctx);
            };
          },
        });
      };
      body.querySelectorAll('[data-add-unit]').forEach((b) => {
        b.onclick = () => {
          ctx.openModal({
            title: 'Add Unit to Building',
            bodyHtml: `<form id="unit-form" class="form-grid"><div class="form-field"><label>Unit Number</label><input class="input" name="unit_number" required placeholder="B2" /></div><div class="form-field"><label>Type</label><input class="input" name="unit_type" value="1BR Apartment" /></div><div class="form-field"><label>Floor</label><input class="input" name="floor" value="2nd Floor" /></div><div class="form-field"><label>Monthly Rent (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" name="rent" required /></div></form>`,
            footerHtml: `<button class="btn btn-secondary" type="button" id="uf-cancel">Cancel</button><button class="btn btn-primary" type="submit" form="unit-form">Add Unit</button>`,
            onMount: () => {
              document.getElementById('uf-cancel').onclick = ctx.closeModal;
              document.getElementById('unit-form').onsubmit = async (e) => {
                e.preventDefault();
                const fd = new FormData(e.target);
                await ctx.api(`/modules/real_estate/properties/${b.dataset.addUnit}/units`, {
                  method: 'POST',
                  body: JSON.stringify({
                    unit_number: fd.get('unit_number'),
                    unit_type: fd.get('unit_type'),
                    floor: fd.get('floor'),
                    monthly_rent_cents: ctx.parseMoneyToCents(fd.get('rent')),
                  }),
                });
                ctx.closeModal();
                renderRealEstate(root, ctx);
              };
            },
          });
        };
      });
    }
  }

  // =========================================================================
  // 8. MANUFACTURING MODULE (MOs with QC Gate, Quick Log, BOM Recipes, Runs)
  // =========================================================================

  async function renderManufacturing(root, ctx) {
    const [overview, products] = await Promise.all([
      ctx.api('/modules/manufacturing/overview'),
      ctx.api('/products?kind=product'),
    ]);
    const tab = modState.tab.manufacturing;
    const k = overview.kpis;
    const rawMaterials = products.filter((p) => p.manufacturing_role === 'raw' || p.manufacturing_role === 'none');
    const finishedGoods = products.filter((p) => p.manufacturing_role === 'finished' || p.manufacturing_role === 'none');

    root.innerHTML = `
      <section class="kpi-grid">
        <div class="kpi-card"><span class="kpi-label">Open Manufacturing Orders</span><div class="kpi-value num">${k.open_orders}</div><span class="kpi-meta">Planned, staged, active &amp; QC</span></div>
        <div class="kpi-card"><span class="kpi-label">Batches Today</span><div class="kpi-value num" style="color:var(--emerald);">${k.batches_today}</div><span class="kpi-meta">MOs &amp; Quick Log combined</span></div>
        <div class="kpi-card"><span class="kpi-label">Low Raw Materials</span><div class="kpi-value num" style="color:${k.low_raw_materials > 0 ? 'var(--amber)' : 'var(--emerald)'};">${k.low_raw_materials}</div><span class="kpi-meta">Below reorder level</span></div>
        <div class="kpi-card"><span class="kpi-label">Warehouses</span><div class="kpi-value num">${k.warehouses_count}</div><span class="kpi-meta">Active production sites</span></div>
      </section>

      <div class="toolbar">
        <div class="sub-tabs">
          <button data-mtab="orders" class="${tab === 'orders' ? 'active' : ''}">Mfg Orders (${overview.orders.length})</button>
          <button data-mtab="quick" class="${tab === 'quick' ? 'active' : ''}">Quick Log Batch</button>
          <button data-mtab="recipes" class="${tab === 'recipes' ? 'active' : ''}">BOM Recipes (${overview.recipes.length})</button>
          <button data-mtab="runs" class="${tab === 'runs' ? 'active' : ''}">Batch History (${overview.runs.length})</button>
          <button data-mtab="warehouses" class="${tab === 'warehouses' ? 'active' : ''}">Warehouses (${overview.warehouses.length})</button>
        </div>
        ${tab === 'orders' ? '<button class="btn btn-primary btn-sm" id="new-mo-btn">+ Plan Mfg Order</button>' : ''}
        ${tab === 'recipes' ? '<button class="btn btn-primary btn-sm" id="new-bom-btn">+ Add BOM Line</button>' : ''}
        ${tab === 'warehouses' ? '<button class="btn btn-primary btn-sm" id="new-wh-btn">+ Add Warehouse</button>' : ''}
      </div>
      <div id="mfg-body"></div>
    `;

    root.querySelectorAll('[data-mtab]').forEach((b) => {
      b.onclick = () => { modState.tab.manufacturing = b.dataset.mtab; renderManufacturing(root, ctx); };
    });

    const body = document.getElementById('mfg-body');
    if (tab === 'orders') {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>MO Code</th><th>Finished Good &amp; Qty</th><th>Stage</th><th class="text-right">Unit / Total Cost</th><th class="text-right">Next Step</th></tr></thead>
          <tbody>
            ${overview.orders.length === 0
              ? '<tr><td colspan="5"><div class="empty-state"><h3>No manufacturing orders yet</h3><p>Click <strong>+ Plan Mfg Order</strong> to schedule a production run with BOM staging and QC checks.</p></div></td></tr>'
              : overview.orders.map((o) => `
              <tr>
                <td class="num" style="font-weight:700;">${ctx.esc(o.mo_code)}<div style="font-size:12px;color:var(--text-muted);">${ctx.esc(o.warehouse_name)}</div></td>
                <td><strong>${ctx.esc(o.finished_product_name)}</strong><div class="num" style="font-size:12px;color:var(--text-muted);">Target: ${o.target_qty}${o.rework_count ? ` · Reworks: ${o.rework_count}` : ''}</div></td>
                <td><span class="badge ${o.status === 'done' ? 'badge-emerald' : o.status === 'qc_holding' ? 'badge-amber' : o.status === 'failed' ? 'badge-rose' : 'badge-sky'}">${ctx.esc(o.status.replace('_', ' '))}</span></td>
                <td class="text-right num">${o.total_cost_cents > 0 ? `${ctx.esc(ctx.formatMoney(o.unit_cost_cents))}/u · <strong>${ctx.esc(ctx.formatMoney(o.total_cost_cents))}</strong>` : `Overhead: ${ctx.esc(ctx.formatMoney(o.overhead_cents))}`}</td>
                <td class="text-right">
                  <div style="display:inline-flex;gap:5px;flex-wrap:wrap;justify-content:flex-end;">
                    ${o.status === 'planned' ? `<button class="btn btn-primary btn-sm" data-mo-stage="${ctx.esc(o.id)}">Confirm &amp; Stage BOM</button>` : ''}
                    ${o.status === 'staged' ? `<button class="btn btn-primary btn-sm" data-mo-start="${ctx.esc(o.id)}">Start Production</button>` : ''}
                    ${o.status === 'in_progress' ? `<button class="btn btn-primary btn-sm" data-mo-qc="${ctx.esc(o.id)}">Send to QC Gate</button>` : ''}
                    ${o.status === 'qc_holding' ? `<button class="btn btn-success btn-sm" data-mo-dec="${ctx.esc(o.id)}" data-d="pass">QC Pass ✓</button><button class="btn btn-secondary btn-sm" data-mo-dec="${ctx.esc(o.id)}" data-d="rework">Rework</button><button class="btn btn-danger btn-sm" data-mo-dec="${ctx.esc(o.id)}" data-d="scrap">Scrap</button>` : ''}
                  </div>
                </td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;
      document.getElementById('new-mo-btn').onclick = () => {
        if (finishedGoods.length === 0) {
          ctx.toast('Add at least one physical product in Inventory before planning a manufacturing order.', 'error');
          return;
        }
        ctx.openModal({
          title: 'Plan Manufacturing Order',
          bodyHtml: `
            <form id="mo-form" class="form-grid">
              <div class="form-field full"><label>Finished Product</label><select class="select" name="finished_product_id" required>${finishedGoods.map((p) => `<option value="${ctx.esc(p.id)}">${ctx.esc(p.name)} (Stock: ${p.stock_qty})</option>`).join('')}</select></div>
              <div class="form-field"><label>Warehouse</label><select class="select" name="warehouse_id"><option value="">Unassigned</option>${overview.warehouses.map((w) => `<option value="${ctx.esc(w.id)}">${ctx.esc(w.name)}</option>`).join('')}</select></div>
              <div class="form-field"><label>Target Batch Qty</label><input class="input num" type="number" min="1" name="target_qty" value="1" required /></div>
              <div class="form-field full"><label>Estimated Overhead (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0" name="overhead" value="0.00" /></div>
            </form>`,
          footerHtml: `<button class="btn btn-secondary" type="button" id="mo-cancel">Cancel</button><button class="btn btn-primary" type="submit" form="mo-form">Plan MO</button>`,
          onMount: () => {
            document.getElementById('mo-cancel').onclick = ctx.closeModal;
            document.getElementById('mo-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api('/modules/manufacturing/orders', {
                  method: 'POST',
                  body: JSON.stringify({
                    warehouse_id: fd.get('warehouse_id') || null,
                    finished_product_id: fd.get('finished_product_id'),
                    target_qty: parseFloat(fd.get('target_qty')),
                    overhead_cents: ctx.parseMoneyToCents(fd.get('overhead')),
                  }),
                });
                ctx.closeModal();
                renderManufacturing(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      };
      body.querySelectorAll('[data-mo-stage]').forEach((b) => {
        b.onclick = async () => { try { await ctx.api(`/modules/manufacturing/orders/${b.dataset.moStage}/stage`, { method: 'POST' }); ctx.toast('BOM materials deducted & staged!', 'success'); renderManufacturing(root, ctx); } catch (err) { ctx.toast(err.message, 'error'); } };
      });
      body.querySelectorAll('[data-mo-start]').forEach((b) => {
        b.onclick = async () => { await ctx.api(`/modules/manufacturing/orders/${b.dataset.moStart}/start`, { method: 'POST' }); renderManufacturing(root, ctx); };
      });
      body.querySelectorAll('[data-mo-qc]').forEach((b) => {
        b.onclick = async () => { await ctx.api(`/modules/manufacturing/orders/${b.dataset.moQc}/qc`, { method: 'POST' }); renderManufacturing(root, ctx); };
      });
      body.querySelectorAll('[data-mo-dec]').forEach((b) => {
        b.onclick = async () => {
          try {
            await ctx.api(`/modules/manufacturing/orders/${b.dataset.moDec}/complete`, {
              method: 'POST',
              body: JSON.stringify({ decision: b.dataset.d, scrap_qty: 0, overhead_account: 'Cash' }),
            });
            ctx.toast(`QC Gate: ${b.dataset.d.toUpperCase()} recorded!`, 'success');
            ctx.state.dashboard = null;
            renderManufacturing(root, ctx);
          } catch (err) { ctx.toast(err.message, 'error'); }
        };
      });
    } else if (tab === 'quick') {
      if (finishedGoods.length === 0) {
        body.innerHTML = `<div class="card"><div class="empty-state"><h3>No products in inventory yet</h3><p>Add finished goods and raw materials in Inventory to log production batches.</p><button type="button" class="btn btn-primary btn-sm" id="mfg-quick-add-prod">+ Add Product</button></div></div>`;
        document.getElementById('mfg-quick-add-prod').onclick = () => ctx.openProductModal(null, 'product');
        return;
      }
      body.innerHTML = `
        <div class="card"><div class="card-header"><div><h2 class="card-title">Quick Log Production Batch</h2><p class="card-subtitle">Deducts raw materials, books overhead expense, and updates finished stock moving-average unit cost in one transaction</p></div></div>
        <div class="card-body">
          <form id="ql-form" class="form-grid">
            <div class="form-field"><label>Finished Product</label><select class="select" name="finished_product_id" required>${finishedGoods.map((p) => `<option value="${ctx.esc(p.id)}">${ctx.esc(p.name)} (Stock: ${p.stock_qty})</option>`).join('')}</select></div>
            <div class="form-field"><label>Yield Quantity Produced</label><input class="input num" type="number" min="1" name="yield_qty" value="1" required /></div>
            <div class="form-field"><label>Raw Material Consumed (optional)</label><select class="select" name="material_id"><option value="">None / Overhead only</option>${rawMaterials.map((m) => `<option value="${ctx.esc(m.id)}">${ctx.esc(m.name)} (Avail: ${m.stock_qty} ${ctx.esc(m.uom)})</option>`).join('')}</select></div>
            <div class="form-field"><label>Raw Material Qty Consumed</label><input class="input num" type="number" step="0.1" min="0" name="mat_qty" value="0" /></div>
            <div class="form-field"><label>Overhead Cost (Labour/Power)</label><input class="input num" type="number" step="0.01" min="0" name="overhead" value="0.00" /></div>
            <div class="form-field"><label>Overhead Paid From</label><select class="select" name="overhead_account"><option value="Cash">Cash</option><option value="Mpesa">M-Pesa</option><option value="Bank">Bank</option></select></div>
            <div class="form-field full"><label>Warehouse (optional)</label><select class="select" name="warehouse_name"><option value="">Unassigned</option>${overview.warehouses.map((w) => `<option value="${ctx.esc(w.name)}">${ctx.esc(w.name)}</option>`).join('')}</select></div>
            <div class="form-field full"><button class="btn btn-primary" type="submit">Publish Batch to Stock</button></div>
          </form>
        </div></div>
      `;
      document.getElementById('ql-form').onsubmit = async (e) => {
        e.preventDefault();
        const fd = new FormData(e.target);
        const mid = fd.get('material_id');
        try {
          const run = await ctx.api('/modules/manufacturing/quick-log', {
            method: 'POST',
            body: JSON.stringify({
              finished_product_id: fd.get('finished_product_id'),
              yield_qty: parseFloat(fd.get('yield_qty')),
              materials: mid ? [{ material_id: mid, qty_consumed: parseFloat(fd.get('mat_qty') || '0') }] : [],
              overhead_cents: ctx.parseMoneyToCents(fd.get('overhead')),
              overhead_account: fd.get('overhead_account'),
              warehouse_name: fd.get('warehouse_name') || null,
            }),
          });
          ctx.toast(`Batch ${run.batch_code} published! Unit cost: ${ctx.formatMoney(run.unit_cost_cents)}`, 'success');
          ctx.state.dashboard = null;
          modState.tab.manufacturing = 'runs';
          renderManufacturing(root, ctx);
        } catch (err) { ctx.toast(err.message, 'error'); }
      };
    } else if (tab === 'recipes') {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Finished Product</th><th>Raw Material</th><th class="text-right">Qty / Unit</th><th class="text-right">Material Stock</th><th class="text-right">Action</th></tr></thead>
          <tbody>
            ${overview.recipes.length === 0
              ? '<tr><td colspan="5"><div class="empty-state"><h3>No BOM recipes defined yet</h3><p>Link finished goods to their required raw materials using <strong>+ Add BOM Line</strong>.</p></div></td></tr>'
              : overview.recipes.map((r) => `
              <tr>
                <td><strong>${ctx.esc(r.finished_product_name)}</strong></td>
                <td>${ctx.esc(r.material_name)}</td>
                <td class="text-right num">${r.quantity_per_unit} ${ctx.esc(r.material_uom)}</td>
                <td class="text-right num"><span class="badge ${r.material_stock_qty <= 15 ? 'badge-amber' : 'badge-emerald'}">${r.material_stock_qty}</span></td>
                <td class="text-right"><button class="btn btn-danger btn-sm" data-del-bom="${ctx.esc(r.id)}">Remove</button></td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;
      document.getElementById('new-bom-btn').onclick = () => {
        if (products.length < 2) {
          ctx.toast('Add at least two physical products (a finished good and a raw material) in Inventory first.', 'error');
          return;
        }
        ctx.openModal({
          title: 'Add Bill of Materials Line',
          bodyHtml: `
            <form id="bom-form" class="form-grid">
              <div class="form-field full"><label>Finished Product</label><select class="select" name="finished_product_id">${products.map((p) => `<option value="${ctx.esc(p.id)}">${ctx.esc(p.name)}</option>`).join('')}</select></div>
              <div class="form-field"><label>Raw Material</label><select class="select" name="material_product_id">${products.map((p) => `<option value="${ctx.esc(p.id)}">${ctx.esc(p.name)}</option>`).join('')}</select></div>
              <div class="form-field"><label>Qty Required per 1 Unit</label><input class="input num" type="number" step="0.01" min="0.01" name="quantity_per_unit" value="1" required /></div>
            </form>`,
          footerHtml: `<button class="btn btn-secondary" type="button" id="bm-cancel">Cancel</button><button class="btn btn-primary" type="submit" form="bom-form">Save Recipe</button>`,
          onMount: () => {
            document.getElementById('bm-cancel').onclick = ctx.closeModal;
            document.getElementById('bom-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api('/modules/manufacturing/recipes', {
                  method: 'POST',
                  body: JSON.stringify({
                    finished_product_id: fd.get('finished_product_id'),
                    material_product_id: fd.get('material_product_id'),
                    quantity_per_unit: parseFloat(fd.get('quantity_per_unit')),
                  }),
                });
                ctx.closeModal();
                renderManufacturing(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      };
      body.querySelectorAll('[data-del-bom]').forEach((b) => {
        b.onclick = async () => { await ctx.api(`/modules/manufacturing/recipes/${b.dataset.delBom}`, { method: 'DELETE' }); renderManufacturing(root, ctx); };
      });
    } else if (tab === 'warehouses') {
      body.innerHTML = overview.warehouses.length === 0
        ? '<div class="card"><div class="empty-state"><h3>No warehouses registered yet</h3><p>Click <strong>+ Add Warehouse</strong> above to register your production sites.</p></div></div>'
        : `
          <div class="room-grid">
            ${overview.warehouses.map((w) => `
              <div class="room-card">
                <div style="display:flex;justify-content:space-between;align-items:center;">
                  <strong>${ctx.esc(w.name)}</strong>
                  <span class="badge badge-sky">Active</span>
                </div>
                <div style="font-size:13px;color:var(--text-muted);">${ctx.esc(w.location || 'No location specified')}</div>
                <div style="display:flex;justify-content:flex-end;">
                  <button class="btn btn-danger btn-sm" data-del-wh="${ctx.esc(w.id)}">Remove</button>
                </div>
              </div>`).join('')}
          </div>
        `;
      document.getElementById('new-wh-btn')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Add Manufacturing Warehouse',
          bodyHtml: `
            <form id="wh-form" class="form-grid">
              <div class="form-field full"><label>Warehouse Name</label><input class="input" name="name" required placeholder="e.g. Industrial Area Plant" /></div>
              <div class="form-field full"><label>Location</label><input class="input" name="location" placeholder="City / address" /></div>
            </form>`,
          footerHtml: `<button class="btn btn-secondary" type="button" id="wh-cancel">Cancel</button><button class="btn btn-primary" type="submit" form="wh-form">Add Warehouse</button>`,
          onMount: () => {
            document.getElementById('wh-cancel').onclick = ctx.closeModal;
            document.getElementById('wh-form').onsubmit = async (e) => {
              e.preventDefault();
              try {
                await ctx.api('/modules/manufacturing/warehouses', {
                  method: 'POST',
                  body: JSON.stringify(Object.fromEntries(new FormData(e.target).entries())),
                });
                ctx.toast('Warehouse added.', 'success');
                ctx.closeModal();
                renderManufacturing(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });
      body.querySelectorAll('[data-del-wh]').forEach((b) => {
        b.onclick = async () => {
          if (!confirm('Remove this warehouse?')) return;
          try {
            await ctx.api(`/modules/manufacturing/warehouses/${b.dataset.delWh}`, { method: 'DELETE' });
            renderManufacturing(root, ctx);
          } catch (err) { ctx.toast(err.message, 'error'); }
        };
      });
    } else {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Batch Code</th><th>Date</th><th>Finished Good</th><th>Source</th><th class="text-right">Yield</th><th class="text-right">Unit Cost</th><th class="text-right">Total Cost</th></tr></thead>
          <tbody>
            ${overview.runs.length === 0
              ? '<tr><td colspan="7"><div class="empty-state"><h3>No production batches logged yet</h3><p>Complete a Manufacturing Order or use Quick Log Batch to record output.</p></div></td></tr>'
              : overview.runs.map((r) => `
              <tr>
                <td class="num" style="font-weight:700;">${ctx.esc(r.batch_code)}</td>
                <td class="num">${ctx.esc(r.run_date)}</td>
                <td><strong>${ctx.esc(r.finished_product_name)}</strong></td>
                <td><span class="badge badge-sky">${r.source === 'mo' ? 'Mfg Order' : 'Quick Log'}</span></td>
                <td class="text-right num">${r.yield_qty}</td>
                <td class="text-right num">${ctx.esc(ctx.formatMoney(r.unit_cost_cents))}</td>
                <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(r.total_cost_cents))}</td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;
    }
  }

  function getActiveTab(moduleId) {
    return modState.tab[moduleId] || getMeta(moduleId).subNav[0]?.id || '';
  }

  function setActiveTab(moduleId, tabId) {
    modState.tab[moduleId] = tabId;
  }

  // --- Odoo-Style Apps Store (#apps_store) ---

  function renderAppsStore(root, ctx) {
    const isAdmin = ctx.state.user?.role === 'admin';
    const enabled = new Set(ctx.state.settings.enabled_modules || []);
    const primary = ctx.state.settings.primary_module || '';
    const modStats = ctx.state.dashboard?.module_stats || {};
    let filterText = '';
    let filterMode = 'all';

    function draw() {
      const needle = filterText.trim().toLowerCase();
      const filtered = CATALOG.filter((m) => {
        if (filterMode === 'installed' && !enabled.has(m.id)) return false;
        if (filterMode === 'available' && enabled.has(m.id)) return false;
        if (!needle) return true;
        return m.name.toLowerCase().includes(needle) || m.tagline.toLowerCase().includes(needle);
      });

      root.innerHTML = `
        <div class="toolbar">
          <div class="sub-tabs">
            <button data-af="all" class="${filterMode === 'all' ? 'active' : ''}">All Apps (${CATALOG.length})</button>
            <button data-af="installed" class="${filterMode === 'installed' ? 'active' : ''}">Installed (${enabled.size})</button>
            <button data-af="available" class="${filterMode === 'available' ? 'active' : ''}">Available (${CATALOG.length - enabled.size})</button>
          </div>
          <div class="filter-group">
            <input class="input" id="apps-store-search" style="width:240px;" placeholder="Search industry apps..." value="${ctx.esc(filterText)}" />
          </div>
        </div>

        <div class="apps-store-grid">
          ${filtered.map((m) => {
            const isInst = enabled.has(m.id);
            const isPrim = primary === m.id;
            const liveStat = modStats[m.id];
            return `
              <div class="apps-store-card ${isInst ? 'installed' : ''}">
                <div class="apps-store-top">
                  <div class="setup-app-icon" style="background:${m.accent};">${m.icon}</div>
                  <div style="min-width:0;flex:1;">
                    <div style="display:flex;align-items:center;gap:6px;flex-wrap:wrap;">
                      <strong style="font-size:15px;">${ctx.esc(m.name)}</strong>
                      ${isPrim ? '<span class="badge badge-primary">Primary</span>' : isInst ? '<span class="badge badge-emerald">Installed</span>' : '<span class="badge badge-muted">Not installed</span>'}
                      ${isInst && liveStat?.badge ? `<span class="badge badge-sky">${ctx.esc(liveStat.badge)}</span>` : ''}
                    </div>
                    <p style="margin:5px 0 0;font-size:12.5px;color:var(--text-muted);line-height:1.45;">${ctx.esc(m.tagline)}</p>
                  </div>
                </div>
                <div style="display:flex;gap:6px;flex-wrap:wrap;">
                  ${m.subNav.map((s) => `<span class="badge badge-muted" style="font-weight:500;">${ctx.esc(s.label)}</span>`).join('')}
                </div>
                <div class="apps-store-actions">
                  ${isInst ? `<button class="btn btn-secondary btn-sm" data-open-mod="${ctx.esc(m.id)}">Open App →</button>` : '<span style="font-size:12px;color:var(--text-soft);">Ready to activate</span>'}
                  ${isAdmin ? `
                    <div style="display:inline-flex;gap:6px;">
                      ${isInst && !isPrim ? `<button class="btn btn-ghost btn-sm" data-set-primary="${ctx.esc(m.id)}">Set Primary</button>` : ''}
                      ${isInst
                        ? (isPrim
                          ? '<span style="font-size:12px;color:var(--text-soft);padding:5px 6px;">Primary module</span>'
                          : `<button class="btn btn-danger btn-sm" data-uninstall-mod="${ctx.esc(m.id)}">Remove</button>`)
                        : `<button class="btn btn-primary btn-sm" data-install-mod="${ctx.esc(m.id)}">Install App</button>`}
                    </div>
                  ` : ''}
                </div>
              </div>
            `;
          }).join('')}
        </div>
      `;

      root.querySelectorAll('[data-af]').forEach((b) => {
        b.onclick = () => { filterMode = b.dataset.af; draw(); };
      });
      const sEl = document.getElementById('apps-store-search');
      sEl.oninput = (e) => {
        filterText = e.target.value;
        draw();
        const nextEl = document.getElementById('apps-store-search');
        if (nextEl) { nextEl.focus(); nextEl.setSelectionRange(filterText.length, filterText.length); }
      };
      root.querySelectorAll('[data-open-mod]').forEach((b) => {
        b.onclick = () => ctx.navigate(`mod_${b.dataset.openMod}`);
      });

      const persistModules = async (nextPrimary, nextEnabled, successMsg) => {
        try {
          ctx.state.settings = await ctx.api('/settings/modules', {
            method: 'PUT',
            body: JSON.stringify({
              primary_module: nextPrimary,
              enabled_modules: nextEnabled,
              seed_missing_demo: false,
            }),
          });
          ctx.state.dashboard = null;
          ctx.toast(successMsg, 'success');
          await ctx.refreshCurrentRoute();
        } catch (err) {
          ctx.toast(err.message, 'error');
        }
      };

      root.querySelectorAll('[data-install-mod]').forEach((b) => {
        b.onclick = () => {
          const mid = b.dataset.installMod;
          const next = Array.from(new Set([...enabled, mid]));
          persistModules(primary || mid, next, `${getMeta(mid).name} installed! Available now in your App Switcher.`);
        };
      });
      root.querySelectorAll('[data-uninstall-mod]').forEach((b) => {
        b.onclick = () => {
          const mid = b.dataset.uninstallMod;
          if (!confirm(`Remove ${getMeta(mid).name} from your active workspace apps? Existing database records are preserved if you reinstall later.`)) return;
          const next = Array.from(enabled).filter((x) => x !== mid);
          persistModules(primary, next, `${getMeta(mid).name} removed from active apps.`);
        };
      });
      root.querySelectorAll('[data-set-primary]').forEach((b) => {
        b.onclick = () => {
          const mid = b.dataset.setPrimary;
          const next = Array.from(new Set([mid, ...enabled]));
          persistModules(mid, next, `${getMeta(mid).name} is now your primary module.`);
        };
      });
    }

    draw();
  }

  const EXTERNAL_RENDERERS = {};

  function registerModule(meta, defaultTab, renderFn) {
    if (!CATALOG.some((m) => m.id === meta.id)) {
      CATALOG.push(meta);
    }
    modState.tab[meta.id] = defaultTab || meta.subNav?.[0]?.id || '';
    EXTERNAL_RENDERERS[meta.id] = renderFn;
  }

  async function renderModuleRoute(moduleId, root, ctx) {
    // Guard: if module is not installed, guide user to Apps Store instead of rendering disabled module
    const installed = ctx.state.settings.enabled_modules || [];
    if (!installed.includes(moduleId)) {
      const meta = getMeta(moduleId);
      root.innerHTML = `
        <div class="card"><div class="empty-state">
          <h3>${ctx.esc(meta.name)} is not installed</h3>
          <p>Install this business module from Bizzy Apps to activate its PoS and operational screens.</p>
          <button class="btn btn-primary" id="go-apps-store">Open Bizzy Apps</button>
        </div></div>
      `;
      document.getElementById('go-apps-store').onclick = () => ctx.navigate('apps_store');
      return;
    }

    root.innerHTML = '<div class="empty-state"><p>Loading module...</p></div>';
    try {
      if (EXTERNAL_RENDERERS[moduleId]) {
        await EXTERNAL_RENDERERS[moduleId](root, ctx);
        return;
      }
      switch (moduleId) {
        case 'retail': await renderRetail(root, ctx); break;
        case 'wholesale': await renderWholesale(root, ctx); break;
        case 'restaurant': await renderRestaurant(root, ctx); break;
        case 'hotel': await renderHotel(root, ctx); break;
        case 'service': await renderService(root, ctx); break;
        case 'courier': await renderCourier(root, ctx); break;
        case 'real_estate': await renderRealEstate(root, ctx); break;
        case 'manufacturing': await renderManufacturing(root, ctx); break;
        default: root.innerHTML = '<div class="empty-state"><p>Unknown industry module.</p></div>';
      }
    } catch (err) {
      ctx.toast(err.message, 'error');
      root.innerHTML = `<div class="empty-state"><h3>Failed to load module</h3><p>${ctx.esc(err.message)}</p></div>`;
    }
  }

  window.BizzyModules = {
    CATALOG,
    getMeta,
    getActiveTab,
    setActiveTab,
    openMoveMoneyModal,
    renderModuleRoute,
    renderAppsStore,
    registerModule,
    mountPaymentPicker,
    readPaymentPicker,
    openReceiptModal,
  };
})();
