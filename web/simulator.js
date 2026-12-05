(() => {
  'use strict';

  const SIM_ICONS = {
    office: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M3 21h18"/><path d="M5 21V7l8-4v18"/><path d="M19 21V11l-6-4"/><path d="M9 9h.01M9 13h.01M9 17h.01"/></svg>',
    car: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M5 17H3a1 1 0 0 1-1-1v-4l2.4-5.4A2 2 0 0 1 6.2 5h11.6a2 2 0 0 1 1.8 1.6L22 12v4a1 1 0 0 1-1 1h-2"/><circle cx="7.5" cy="17.5" r="2.5"/><circle cx="16.5" cy="17.5" r="2.5"/><path d="M10 17h4"/></svg>',
    team: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M19 8v6M22 11h-6"/></svg>',
    loan: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="2" y="6" width="20" height="12" rx="2"/><circle cx="12" cy="12" r="2.5"/><path d="M6 12h.01M18 12h.01"/></svg>',
    home: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M3 10.5L12 3l9 7.5"/><path d="M5 9.5V20a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V9.5"/><path d="M9 21v-6h6v6"/></svg>',
    goal: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="5"/><circle cx="12" cy="12" r="1.5" fill="currentColor"/></svg>',
    spark: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 2l2.4 7.2L22 12l-7.6 2.8L12 22l-2.4-7.2L2 12l7.6-2.8z"/></svg>',
    alert: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z"/><line x1="12" y1="9" x2="12" y2="13"/><line x1="12" y1="17" x2="12.01" y2="17"/></svg>',
    check: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2"><polyline points="20 6 9 17 4 12"/></svg>',
    refresh: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="23 4 23 10 17 10"/><path d="M20.49 15a9 9 0 1 1-2.12-9.36L23 10"/></svg>',
  };

  const PATHWAY_ACCENTS = {
    workspace_upgrade: 'linear-gradient(135deg, #1d4ed8 0%, #0284c7 55%, #06b6d4 100%)',
    car_loan: 'linear-gradient(135deg, #0369a1 0%, #0ea5e9 55%, #22d3ee 100%)',
    hire_staff: 'linear-gradient(135deg, #1e40af 0%, #2563eb 55%, #38bdf8 100%)',
    business_loan: 'linear-gradient(135deg, #0f766e 0%, #0891b2 55%, #06b6d4 100%)',
    goal_planner: 'linear-gradient(135deg, #1d4ed8 0%, #0891b2 60%, #14b8a6 100%)',
    home_upgrade: 'linear-gradient(135deg, #1e3a8a 0%, #0284c7 55%, #22d3ee 100%)',
  };

  const simState = {
    phase: 'pick', // 'pick' | 'wizard' | 'result'
    loading: false,
    evaluating: false,
    error: null,
    snapshot: null,
    pathways: [],
    pathwayId: null,
    pathwayMeta: null,
    questions: [],
    stepIndex: 0,
    answers: {},
    visitedIds: [],
    stressDropPct: 20,
    result: null,
  };

  let whatIfTimer = null;

  function fmtNum(val, sym, compact = false) {
    const n = Number(val) || 0;
    const sign = n < -0.5 ? '-' : '';
    const abs = Math.abs(n);
    const prefix = sym || '$';
    if (compact) {
      if (abs >= 1_000_000) return `${sign}${prefix}${(abs / 1_000_000).toFixed(1)}M`;
      if (abs >= 10_000) return `${sign}${prefix}${(abs / 1_000).toFixed(0)}k`;
      if (abs >= 1_000) return `${sign}${prefix}${(abs / 1_000).toFixed(1)}k`;
    }
    const rounded = Math.round(abs).toLocaleString('en-US');
    return `${sign}${prefix}${rounded}`;
  }

  function fmtAnswerChip(q, val, sym) {
    if (q.kind === 'choice') {
      const opt = (q.options || []).find((o) => o.value === val);
      return opt ? opt.label : String(val);
    }
    if (q.kind === 'toggle') return val ? 'Yes' : 'No';
    if (q.kind === 'money') return fmtNum(val, sym, true);
    if (q.kind === 'percent') return `${val}%`;
    if (q.kind === 'months') return `${val} mo`;
    if (q.suffix) return `${val} ${q.suffix}`;
    return String(val);
  }

  function isInteracting() {
    return simState.phase === 'wizard' || simState.phase === 'result';
  }

  async function ensureSnapshot(ctx, force = false) {
    if (simState.snapshot && !force) return;
    simState.loading = true;
    simState.error = null;
    try {
      const data = await ctx.api('/simulator/snapshot');
      simState.snapshot = data.snapshot;
      simState.pathways = data.pathways || [];
    } catch (err) {
      simState.error = err.message || 'Could not load live financial snapshot.';
      ctx.toast(simState.error, 'error');
    } finally {
      simState.loading = false;
    }
  }

  async function startPathway(pathwayId, root, ctx) {
    simState.pathwayId = pathwayId;
    simState.answers = {};
    simState.visitedIds = [];
    simState.stepIndex = 0;
    simState.result = null;
    simState.stressDropPct = 20;
    simState.phase = 'wizard';
    simState.loading = true;
    renderInto(root, ctx);

    try {
      const data = await ctx.api('/simulator/pathway', {
        method: 'POST',
        body: JSON.stringify({ pathway_id: pathwayId, answers: {} }),
      });
      simState.pathwayMeta = data.pathway;
      simState.snapshot = data.snapshot;
      simState.questions = data.questions || [];
      simState.stepIndex = 0;
    } catch (err) {
      ctx.toast(err.message, 'error');
      simState.phase = 'pick';
    } finally {
      simState.loading = false;
      renderInto(root, ctx);
    }
  }

  async function syncPathwayQuestions(ctx) {
    const data = await ctx.api('/simulator/pathway', {
      method: 'POST',
      body: JSON.stringify({
        pathway_id: simState.pathwayId,
        answers: simState.answers,
      }),
    });
    simState.pathwayMeta = data.pathway;
    simState.questions = data.questions || [];
    return data;
  }

  async function runEvaluation(root, ctx, { updateOnlyResultPanel = false } = {}) {
    simState.evaluating = true;
    if (!updateOnlyResultPanel) {
      simState.phase = 'result';
      renderInto(root, ctx);
    }
    try {
      const result = await ctx.api('/simulator/evaluate', {
        method: 'POST',
        body: JSON.stringify({
          pathway_id: simState.pathwayId,
          answers: simState.answers,
          stress_income_drop_pct: simState.stressDropPct,
        }),
      });
      simState.result = result;
      simState.evaluating = false;
      if (updateOnlyResultPanel) {
        patchResultDynamicAreas(root, ctx);
      } else {
        renderInto(root, ctx);
      }
    } catch (err) {
      simState.evaluating = false;
      ctx.toast(err.message, 'error');
      renderInto(root, ctx);
    }
  }

  function render(root, ctx) {
    if (!simState.snapshot && !simState.loading) {
      simState.loading = true;
      renderInto(root, ctx);
      ensureSnapshot(ctx, true).then(() => renderInto(root, ctx));
      return;
    }
    renderInto(root, ctx);
  }

  function renderInto(root, ctx) {
    if (!root) return;
    if (simState.loading && !simState.snapshot) {
      root.innerHTML = `
        <div class="card sim-loading-card">
          <div class="boot-spinner"></div>
          <p style="margin:12px 0 0;color:var(--text-muted);font-weight:500;">Analyzing your live cash flow, accounts, and ledger history...</p>
        </div>
      `;
      return;
    }

    if (simState.phase === 'wizard') {
      renderWizardPhase(root, ctx);
    } else if (simState.phase === 'result') {
      renderResultPhase(root, ctx);
    } else {
      renderPickPhase(root, ctx);
    }
  }

  // ── Phase 1: Live Financial Pulse & Pathway Picker ────────────────────────

  function renderPickPhase(root, ctx) {
    const { esc } = ctx;
    const s = simState.snapshot || {};
    const sym = s.currency_symbol || ctx.state.settings.currency_symbol || '$';
    const netPos = (s.net_monthly_cash_flow || 0) >= 0;

    const detectedChips = [];
    if (s.months_analyzed > 0) {
      detectedChips.push(`Analyzed ${s.months_analyzed} mo of ledger data`);
    } else {
      detectedChips.push('Manual baseline wizard ready');
    }
    if (s.detected_rent > 0) detectedChips.push(`Detected rent: ${fmtNum(s.detected_rent, sym, true)}/mo`);
    if (s.employee_count > 0) detectedChips.push(`${s.employee_count} active team account${s.employee_count === 1 ? '' : 's'}`);
    if (s.gross_margin > 0) detectedChips.push(`Est. gross margin: ${Math.round(s.gross_margin * 100)}%`);
    if (s.total_outstanding_debt > 0) detectedChips.push(`Open payables: ${fmtNum(s.total_outstanding_debt, sym, true)}`);

    root.innerHTML = `
      <div class="sim-container">
        <section class="sim-pulse-banner">
          <div class="sim-pulse-top">
            <div>
              <div class="sim-eyebrow">
                ${SIM_ICONS.spark}
                <span>LIVE FINANCIAL PULSE · ${esc(s.profile_name || ctx.state.settings.company_name || 'Workspace')}</span>
              </div>
              <h2 class="sim-hero-title">Test Big Decisions Before You Commit</h2>
              <p class="sim-hero-sub">
                Choose a scenario below. Bizzy combines your live SQLite ledger, Cash/M-Pesa/Bank reserves, and adaptive follow-up questions to score affordability and simulate 12-month Base vs. Downturn cash flow.
              </p>
            </div>
            <button type="button" class="btn btn-sm sim-pulse-refresh" id="sim-refresh-snap-btn">
              ${SIM_ICONS.refresh} Refresh Live Data
            </button>
          </div>

          <div class="sim-pulse-kpis">
            <div class="sim-pulse-kpi">
              <span class="sim-pulse-label">Avg Monthly Inflow</span>
              <span class="sim-pulse-val num">${esc(fmtNum(s.monthly_income, sym))}</span>
            </div>
            <div class="sim-pulse-kpi">
              <span class="sim-pulse-label">Avg Monthly Outflow</span>
              <span class="sim-pulse-val num">${esc(fmtNum(s.total_monthly_outflow, sym))}</span>
            </div>
            <div class="sim-pulse-kpi">
              <span class="sim-pulse-label">Net Monthly Surplus</span>
              <span class="sim-pulse-val num ${netPos ? 'sim-pos-tint' : 'sim-neg-tint'}">${netPos ? '+' : ''}${esc(fmtNum(s.net_monthly_cash_flow, sym))}</span>
            </div>
            <div class="sim-pulse-kpi">
              <span class="sim-pulse-label">Liquid Reserves</span>
              <span class="sim-pulse-val num">${esc(fmtNum(s.liquid_cash, sym))}</span>
            </div>
            <div class="sim-pulse-kpi">
              <span class="sim-pulse-label">Current Runway</span>
              <span class="sim-pulse-val num">${(s.current_runway_months || 0).toFixed(1)} mo</span>
            </div>
          </div>

          <div class="sim-pulse-chips">
            ${detectedChips.map((c) => `<span class="sim-pulse-chip">${esc(c)}</span>`).join('')}
          </div>
        </section>

        <section>
          <div class="sim-section-header">
            <div>
              <h3>Choose a Decision Pathway</h3>
              <p>Each pathway branches dynamically based on your live workspace records and answers.</p>
            </div>
          </div>

          <div class="sim-pathway-grid">
            ${(simState.pathways || []).map((p) => {
              const accent = PATHWAY_ACCENTS[p.id] || PATHWAY_ACCENTS.workspace_upgrade;
              const icon = SIM_ICONS[p.icon_key] || SIM_ICONS.spark;
              return `
                <button type="button" class="sim-pathway-card" data-pathway="${esc(p.id)}">
                  <div class="sim-pathway-head">
                    <div class="sim-pathway-icon" style="background:${accent};">${icon}</div>
                    <span class="badge badge-sky">${esc(p.tag)}</span>
                  </div>
                  <div class="sim-pathway-title">${esc(p.title)}</div>
                  <div class="sim-pathway-desc">${esc(p.subtitle)}</div>
                  <div class="sim-pathway-cta">
                    <span>Start adaptive pathway</span>
                    <span class="sim-arrow">→</span>
                  </div>
                </button>
              `;
            }).join('')}
          </div>
        </section>
      </div>
    `;

    document.getElementById('sim-refresh-snap-btn')?.addEventListener('click', async () => {
      await ensureSnapshot(ctx, true);
      ctx.toast('Financial snapshot refreshed from live ledger.', 'success');
      renderInto(root, ctx);
    });

    root.querySelectorAll('[data-pathway]').forEach((btn) => {
      btn.addEventListener('click', () => startPathway(btn.dataset.pathway, root, ctx));
    });
  }

  // ── Phase 2: Adaptive Branching Question Wizard ───────────────────────────

  function renderWizardPhase(root, ctx) {
    const { esc } = ctx;
    const qs = simState.questions || [];
    const total = Math.max(1, qs.length);
    if (simState.stepIndex >= qs.length) simState.stepIndex = Math.max(0, qs.length - 1);
    const q = qs[simState.stepIndex];
    const meta = simState.pathwayMeta || { title: 'Financial Simulator' };
    const sym = (simState.snapshot && simState.snapshot.currency_symbol) || ctx.state.settings.currency_symbol || '$';

    if (simState.loading && !q) {
      root.innerHTML = `
        <div class="card sim-loading-card">
          <div class="boot-spinner"></div>
          <p style="margin:12px 0 0;color:var(--text-muted);">Loading adaptive pathway...</p>
        </div>
      `;
      return;
    }

    if (!q) {
      simState.phase = 'pick';
      renderPickPhase(root, ctx);
      return;
    }

    const curVal = Object.prototype.hasOwnProperty.call(simState.answers, q.id)
      ? simState.answers[q.id]
      : q.default_value;
    const progressPct = Math.round(((simState.stepIndex + 1) / total) * 100);
    const isLast = simState.stepIndex === qs.length - 1;

    // Prior answered breadcrumbs
    const crumbs = qs
      .slice(0, simState.stepIndex)
      .filter((pq) => Object.prototype.hasOwnProperty.call(simState.answers, pq.id))
      .map((pq, idx) => ({
        idx,
        id: pq.id,
        stage: pq.stage,
        text: fmtAnswerChip(pq, simState.answers[pq.id], sym),
      }));

    let inputHtml = '';
    if (q.kind === 'choice') {
      inputHtml = `
        <div class="sim-choice-list">
          ${(q.options || []).map((o) => {
            const selected = String(curVal) === String(o.value);
            return `
              <button type="button" class="sim-choice-card ${selected ? 'selected' : ''}" data-choice="${esc(o.value)}">
                <div class="sim-choice-radio">${selected ? '<span class="sim-choice-dot"></span>' : ''}</div>
                <div class="sim-choice-body">
                  <div class="sim-choice-top">
                    <span class="sim-choice-label">${esc(o.label)}</span>
                    ${o.badge ? `<span class="badge badge-sky">${esc(o.badge)}</span>` : ''}
                  </div>
                  ${o.subtitle ? `<div class="sim-choice-sub">${esc(o.subtitle)}</div>` : ''}
                </div>
              </button>
            `;
          }).join('')}
        </div>
      `;
    } else if (q.kind === 'toggle') {
      const yesSel = curVal === true || curVal === 'yes' || curVal === 'true';
      inputHtml = `
        <div class="sim-toggle-grid">
          <button type="button" class="sim-choice-card ${yesSel ? 'selected' : ''}" data-toggle="true">
            <div class="sim-choice-radio">${yesSel ? '<span class="sim-choice-dot"></span>' : ''}</div>
            <div class="sim-choice-body">
              <div class="sim-choice-label">Yes</div>
              <div class="sim-choice-sub">Unlock follow-up questions for this option.</div>
            </div>
          </button>
          <button type="button" class="sim-choice-card ${!yesSel ? 'selected' : ''}" data-toggle="false">
            <div class="sim-choice-radio">${!yesSel ? '<span class="sim-choice-dot"></span>' : ''}</div>
            <div class="sim-choice-body">
              <div class="sim-choice-label">No</div>
              <div class="sim-choice-sub">Skip this branch and continue cleanly.</div>
            </div>
          </button>
        </div>
      `;
    } else {
      const numVal = curVal === null || curVal === undefined ? '' : String(curVal);
      const isMoney = q.kind === 'money';
      const stepAttr = q.kind === 'percent' ? '0.5' : 'any';
      inputHtml = `
        <div class="sim-num-wrap">
          ${isMoney ? `<span class="sim-num-prefix">${esc(sym.trim())}</span>` : ''}
          <input
            id="sim-num-input"
            class="sim-num-input num"
            type="number"
            min="0"
            step="${stepAttr}"
            value="${esc(numVal)}"
            placeholder="0"
            autofocus
          />
          ${q.suffix ? `<span class="sim-num-suffix">${esc(q.suffix)}</span>` : ''}
        </div>
        ${(q.quick_numbers && q.quick_numbers.length > 0) ? `
          <div class="sim-quick-chips">
            <span class="sim-quick-label">Quick fill:</span>
            ${q.quick_numbers.map((n) => `
              <button type="button" class="sim-quick-chip num" data-quick="${n}">
                ${isMoney ? esc(fmtNum(n, sym, true)) : esc(String(n) + (q.suffix ? ' ' + q.suffix : ''))}
              </button>
            `).join('')}
          </div>
        ` : ''}
      `;
    }

    root.innerHTML = `
      <div class="sim-container sim-wizard-wrap">
        <div class="sim-wizard-topbar">
          <button type="button" class="btn btn-ghost btn-sm" id="sim-exit-wizard-btn">← All Scenarios</button>
          <div class="sim-wizard-meta">
            <span class="badge badge-sky">${esc(meta.title)}</span>
            <span class="sim-step-counter num">Step ${simState.stepIndex + 1} of ${total}</span>
          </div>
        </div>

        <div class="sim-progress-track">
          <div class="sim-progress-fill" style="width:${progressPct}%;"></div>
        </div>

        ${crumbs.length > 0 ? `
          <div class="sim-breadcrumbs">
            ${crumbs.map((c) => `
              <button type="button" class="sim-crumb" data-jump="${c.idx}" title="Click to edit ${esc(c.stage)}">
                <span class="sim-crumb-stage">${esc(c.stage)}:</span>
                <strong>${esc(c.text)}</strong>
              </button>
            `).join('')}
          </div>
        ` : ''}

        <div class="card sim-question-card">
          <div class="sim-stage-pill">${esc(q.stage)}</div>
          <h2 class="sim-question-title">${esc(q.title)}</h2>
          ${q.subtitle ? `<p class="sim-question-sub">${esc(q.subtitle)}</p>` : ''}

          <div class="sim-input-area">
            ${inputHtml}
          </div>

          <div class="sim-wizard-footer">
            <button type="button" class="btn btn-secondary" id="sim-prev-btn" ${simState.stepIndex === 0 ? 'disabled' : ''}>
              ← Back
            </button>
            <button type="button" class="btn btn-primary" id="sim-next-btn">
              ${isLast ? 'Run Simulation & Score →' : 'Continue →'}
            </button>
          </div>
        </div>
      </div>
    `;

    // Choice card instant selection
    root.querySelectorAll('[data-choice]').forEach((btn) => {
      btn.addEventListener('click', () => {
        simState.answers[q.id] = btn.dataset.choice;
        advanceStep(q, root, ctx);
      });
    });

    // Toggle card instant selection
    root.querySelectorAll('[data-toggle]').forEach((btn) => {
      btn.addEventListener('click', () => {
        simState.answers[q.id] = btn.dataset.toggle === 'true';
        advanceStep(q, root, ctx);
      });
    });

    // Quick-fill chips
    root.querySelectorAll('[data-quick]').forEach((btn) => {
      btn.addEventListener('click', () => {
        const inp = document.getElementById('sim-num-input');
        if (inp) {
          inp.value = btn.dataset.quick;
          inp.focus();
        }
      });
    });

    // Breadcrumb jump back
    root.querySelectorAll('[data-jump]').forEach((btn) => {
      btn.addEventListener('click', () => {
        simState.stepIndex = parseInt(btn.dataset.jump, 10) || 0;
        renderInto(root, ctx);
      });
    });

    document.getElementById('sim-exit-wizard-btn')?.addEventListener('click', () => {
      simState.phase = 'pick';
      renderInto(root, ctx);
    });

    document.getElementById('sim-prev-btn')?.addEventListener('click', () => {
      if (simState.stepIndex > 0) {
        simState.stepIndex -= 1;
        renderInto(root, ctx);
      }
    });

    const commitCurrentAndAdvance = () => {
      if (q.kind === 'choice') {
        if (!Object.prototype.hasOwnProperty.call(simState.answers, q.id)) {
          simState.answers[q.id] = q.default_value;
        }
      } else if (q.kind === 'toggle') {
        if (!Object.prototype.hasOwnProperty.call(simState.answers, q.id)) {
          simState.answers[q.id] = Boolean(q.default_value);
        }
      } else {
        const inp = document.getElementById('sim-num-input');
        const rawStr = inp ? inp.value.trim() : '';
        const parsed = rawStr === '' ? Number(q.default_value || 0) : Number(rawStr);
        if (!Number.isFinite(parsed) || parsed < 0) {
          ctx.toast('Please enter a valid non-negative number.', 'error');
          inp?.focus();
          return;
        }
        if (!q.allow_zero && parsed <= 0) {
          ctx.toast('Please enter an amount greater than 0 to continue.', 'error');
          inp?.focus();
          return;
        }
        simState.answers[q.id] = parsed;
      }
      advanceStep(q, root, ctx);
    };

    document.getElementById('sim-next-btn')?.addEventListener('click', commitCurrentAndAdvance);
    document.getElementById('sim-num-input')?.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') {
        e.preventDefault();
        commitCurrentAndAdvance();
      }
    });
  }

  async function advanceStep(currentQ, root, ctx) {
    try {
      await syncPathwayQuestions(ctx);
      const updatedIdx = simState.questions.findIndex((item) => item.id === currentQ.id);
      const nextIdx = updatedIdx >= 0 ? updatedIdx + 1 : simState.stepIndex + 1;
      if (nextIdx >= simState.questions.length) {
        await runEvaluation(root, ctx);
      } else {
        simState.stepIndex = nextIdx;
        renderInto(root, ctx);
      }
    } catch (err) {
      ctx.toast(err.message, 'error');
    }
  }

  // ── Phase 3: Results, 12-Month Dual-Line Chart & Live What-If Lab ─────────

  function buildWhatIfSliders(res) {
    const pid = res.pathway_id;
    const ans = simState.answers;
    const s = res.snapshot;
    const sym = s.currency_symbol || '$';
    const sliders = [
      {
        key: '__stress_drop__',
        label: 'Stress-Test Income Dip',
        min: 0,
        max: 50,
        step: 5,
        value: simState.stressDropPct,
        format: (v) => `-${Math.round(v)}%`,
      },
    ];

    const addMoneySlider = (key, label, current, minFrac = 0.4, maxFrac = 1.8) => {
      const base = Math.max(Number(current) || 0, 100);
      const min = Math.max(0, Math.round((base * minFrac) / 100) * 100);
      const max = Math.max(min + 1000, Math.round((base * maxFrac) / 100) * 100);
      const step = Math.max(50, Math.round((max - min) / 40 / 50) * 50);
      sliders.push({
        key,
        label,
        min,
        max,
        step,
        value: Number(current) || 0,
        format: (v) => fmtNum(v, sym),
      });
    };

    if (pid === 'car_loan') {
      if ((ans.car_price || 0) > 0) addMoneySlider('car_price', 'Vehicle Price', ans.car_price, 0.5, 1.6);
      if ((ans.car_funding || 'loan') === 'loan') {
        const price = Number(ans.car_price || 0);
        const dep = Number(ans.car_deposit ?? price * 0.2);
        sliders.push({
          key: 'car_deposit',
          label: 'Upfront Deposit',
          min: 0,
          max: Math.max(1000, Math.round(price * 0.8)),
          step: Math.max(100, Math.round((price * 0.8) / 40 / 100) * 100),
          value: dep,
          format: (v) => fmtNum(v, sym),
        });
        sliders.push({
          key: 'car_term',
          label: 'Repayment Term',
          min: 12,
          max: 72,
          step: 6,
          value: Number(ans.car_term || 48),
          format: (v) => `${Math.round(v)} mo`,
        });
      }
    } else if (pid === 'workspace_upgrade') {
      if ((ans.ws_new_rent || 0) > 0) addMoneySlider('ws_new_rent', 'New Monthly Rent', ans.ws_new_rent, 0.5, 1.8);
      if ((ans.ws_upfront ?? 0) > 0) addMoneySlider('ws_upfront', 'Upfront Deposit & Fit-Out', ans.ws_upfront, 0.25, 1.8);
    } else if (pid === 'hire_staff') {
      sliders.push({
        key: 'hire_count',
        label: 'Number of New Hires',
        min: 1,
        max: Math.max(8, Math.round(Number(ans.hire_count || 1) * 2)),
        step: 1,
        value: Number(ans.hire_count || 1),
        format: (v) => `${Math.round(v)} staff`,
      });
      if ((ans.hire_salary || 0) > 0) addMoneySlider('hire_salary', 'Monthly Salary per Hire', ans.hire_salary, 0.5, 1.6);
    } else if (pid === 'business_loan') {
      if ((ans.bl_total_need || 0) > 0) addMoneySlider('bl_total_need', 'Total Financing Need', ans.bl_total_need, 0.4, 1.8);
      sliders.push({
        key: 'bl_months',
        label: 'Repayment Period',
        min: 3,
        max: 60,
        step: 3,
        value: Number(ans.bl_months || 24),
        format: (v) => `${Math.round(v)} mo`,
      });
    } else if (pid === 'home_upgrade') {
      if ((ans.home_mode || 'mortgage') === 'mortgage' && (ans.home_price || 0) > 0) {
        addMoneySlider('home_price', 'Property Price', ans.home_price, 0.6, 1.5);
        addMoneySlider('home_deposit', 'Down Payment', ans.home_deposit ?? ans.home_price * 0.15, 0.3, 2.0);
      } else if ((ans.home_new_rent || 0) > 0) {
        addMoneySlider('home_new_rent', 'New Monthly Rent', ans.home_new_rent, 0.6, 1.7);
      }
    } else if (pid === 'goal_planner') {
      if ((ans.goal_type || 'emergency') === 'debt_free') {
        addMoneySlider('goal_debt_monthly', 'Monthly Debt Payment', ans.goal_debt_monthly || 1000, 0.5, 2.0);
      } else {
        sliders.push({
          key: 'goal_deadline_months',
          label: 'Target Timeline',
          min: 3,
          max: 48,
          step: 3,
          value: Number(ans.goal_deadline_months || 12),
          format: (v) => `${Math.round(v)} mo`,
        });
      }
    }

    return sliders;
  }

  function renderScoreRingSvg(score, verdict) {
    const r = 48;
    const circ = 2 * Math.PI * r;
    const clamped = Math.max(0, Math.min(100, Number(score) || 0));
    const offset = circ * (1 - clamped / 100);
    const stroke =
      verdict === 'safe' ? '#10b981' : verdict === 'caution' ? '#f59e0b' : '#f43f5e';
    return `
      <div class="sim-score-ring">
        <svg viewBox="0 0 120 120" width="116" height="116">
          <circle cx="60" cy="60" r="${r}" fill="none" stroke="rgba(255,255,255,0.18)" stroke-width="10"/>
          <circle cx="60" cy="60" r="${r}" fill="none" stroke="${stroke}" stroke-width="10"
            stroke-linecap="round"
            stroke-dasharray="${circ.toFixed(1)}"
            stroke-dashoffset="${offset.toFixed(1)}"
            transform="rotate(-90 60 60)"/>
        </svg>
        <div class="sim-score-inner">
          <span class="sim-score-num num">${clamped}</span>
          <span class="sim-score-sub">/ 100</span>
        </div>
      </div>
    `;
  }

  function renderTrajectorySvg(res) {
    const base = res.base_trajectory || [];
    const stress = res.stress_trajectory || [];
    const labels = res.month_labels || [];
    const sym = (res.snapshot && res.snapshot.currency_symbol) || '$';
    if (base.length < 2) return '<div class="empty-state"><p>Not enough points to plot trajectory.</p></div>';

    const W = 640;
    const H = 230;
    const padL = 68;
    const padR = 20;
    const padT = 18;
    const padB = 34;
    const plotW = W - padL - padR;
    const plotH = H - padT - padB;

    const allVals = [...base, ...stress, 0];
    let minV = Math.min(...allVals);
    let maxV = Math.max(...allVals);
    if (Math.abs(maxV - minV) < 1) {
      maxV += 1000;
      minV -= 1000;
    } else {
      const span = maxV - minV;
      maxV += span * 0.1;
      minV -= span * 0.08;
    }

    const xAt = (i) => padL + (i / (base.length - 1)) * plotW;
    const yAt = (v) => padT + ((maxV - v) / (maxV - minV)) * plotH;

    const basePts = base.map((v, i) => `${xAt(i).toFixed(1)},${yAt(v).toFixed(1)}`).join(' ');
    const stressPts = stress.map((v, i) => `${xAt(i).toFixed(1)},${yAt(v).toFixed(1)}`).join(' ');
    const zeroY = yAt(0);
    const areaPath = `M ${xAt(0).toFixed(1)},${yAt(base[0]).toFixed(1)} ` +
      base.map((v, i) => `L ${xAt(i).toFixed(1)},${yAt(v).toFixed(1)}`).join(' ') +
      ` L ${xAt(base.length - 1).toFixed(1)},${(padT + plotH).toFixed(1)} L ${xAt(0).toFixed(1)},${(padT + plotH).toFixed(1)} Z`;

    const ticks = [maxV, (maxV + minV) / 2, minV];
    const labelIndices = [0, 3, 6, 9, 12].filter((i) => i < labels.length);

    const endBase = base[base.length - 1];
    const endStress = stress[stress.length - 1];

    return `
      <div class="sim-chart-legend">
        <span class="sim-legend-item"><span class="sim-legend-line base"></span> Base Case (M12: <strong class="num">${fmtNum(endBase, sym, true)}</strong>)</span>
        <span class="sim-legend-item"><span class="sim-legend-line stress"></span> Stress -${Math.round(res.stress_income_drop_pct)}% (M12: <strong class="num">${fmtNum(endStress, sym, true)}</strong>)</span>
      </div>
      <div class="sim-svg-wrap">
        <svg viewBox="0 0 ${W} ${H}" class="sim-chart-svg" role="img" aria-label="12-month cash reserves projection">
          <defs>
            <linearGradient id="simBaseFill" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stop-color="#06b6d4" stop-opacity="0.28"/>
              <stop offset="100%" stop-color="#1d4ed8" stop-opacity="0.02"/>
            </linearGradient>
          </defs>
          ${ticks.map((t) => {
            const y = yAt(t);
            return `
              <line x1="${padL}" y1="${y.toFixed(1)}" x2="${W - padR}" y2="${y.toFixed(1)}" stroke="var(--border)" stroke-width="1"/>
              <text x="${padL - 8}" y="${(y + 4).toFixed(1)}" text-anchor="end" fill="var(--text-muted)" font-size="11" font-family="inherit">${fmtNum(t, sym, true)}</text>
            `;
          }).join('')}
          ${zeroY >= padT && zeroY <= padT + plotH ? `
            <line x1="${padL}" y1="${zeroY.toFixed(1)}" x2="${W - padR}" y2="${zeroY.toFixed(1)}" stroke="#f43f5e" stroke-opacity="0.55" stroke-width="1.2" stroke-dasharray="4 4"/>
          ` : ''}
          <path d="${areaPath}" fill="url(#simBaseFill)"/>
          <polyline fill="none" stroke="#f59e0b" stroke-width="2.4" stroke-dasharray="6 4" stroke-linecap="round" stroke-linejoin="round" points="${stressPts}"/>
          <polyline fill="none" stroke="#0284c7" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" points="${basePts}"/>
          <circle cx="${xAt(base.length - 1).toFixed(1)}" cy="${yAt(endBase).toFixed(1)}" r="4.5" fill="#06b6d4" stroke="#fff" stroke-width="1.8"/>
          <circle cx="${xAt(stress.length - 1).toFixed(1)}" cy="${yAt(endStress).toFixed(1)}" r="4.2" fill="#f59e0b" stroke="#fff" stroke-width="1.8"/>
          ${labelIndices.map((idx) => `
            <text x="${xAt(idx).toFixed(1)}" y="${H - 10}" text-anchor="middle" fill="var(--text-muted)" font-size="11" font-weight="600">${labels[idx]}</text>
          `).join('')}
        </svg>
      </div>
    `;
  }

  function renderDynamicResultSections(res, esc) {
    const sym = (res.snapshot && res.snapshot.currency_symbol) || '$';
    const verdictLabel =
      res.verdict === 'safe'
        ? 'Safe to Proceed'
        : res.verdict === 'caution'
          ? 'Proceed with Caution'
          : 'High Strain — Hold Off';

    const verdictHero = `
      <section class="sim-verdict-hero verdict-${esc(res.verdict)}">
        <div class="sim-verdict-main">
          ${renderScoreRingSvg(res.readiness_score, res.verdict)}
          <div class="sim-verdict-copy">
            <div class="sim-verdict-pills">
              <span class="sim-verdict-badge">${esc(verdictLabel)}</span>
              <span class="sim-pathway-tag-pill">${esc(res.pathway_title)}</span>
            </div>
            <h2>${esc(res.headline)}</h2>
            <p>${esc(res.summary)}</p>
          </div>
        </div>
        <div class="sim-verdict-actions">
          <button type="button" class="btn btn-sm sim-pulse-refresh" id="sim-edit-answers-btn">Edit Answers</button>
          <button type="button" class="btn btn-sm sim-pulse-refresh" id="sim-new-scenario-btn">New Scenario</button>
        </div>
      </section>
    `;

    const kpisHtml = `
      <div class="sim-kpi-grid">
        <div class="card sim-kpi-card">
          <span class="sim-kpi-label">Monthly Net Impact</span>
          <span class="sim-kpi-val num ${res.net_monthly_impact >= 0 ? 'pos' : 'neg'}">
            ${res.net_monthly_impact >= 0 ? '+' : ''}${esc(fmtNum(res.net_monthly_impact, sym))}/mo
          </span>
          <span class="sim-kpi-sub">
            ${res.monthly_loan_payment > 0 ? `Loan ${esc(fmtNum(res.monthly_loan_payment, sym))}` : 'No new loan'} · Costs ${esc(fmtNum(res.monthly_new_cost, sym))}
          </span>
        </div>
        <div class="card sim-kpi-card">
          <span class="sim-kpi-label">Steady Monthly Cash Flow</span>
          <span class="sim-kpi-val num ${res.steady_state_monthly_cash_flow >= 0 ? 'pos' : 'neg'}">
            ${res.steady_state_monthly_cash_flow >= 0 ? '+' : ''}${esc(fmtNum(res.steady_state_monthly_cash_flow, sym))}/mo
          </span>
          <span class="sim-kpi-sub">Stress (-${Math.round(res.stress_income_drop_pct)}%): ${esc(fmtNum(res.stress_test_monthly_cash_flow, sym))}/mo</span>
        </div>
        <div class="card sim-kpi-card">
          <span class="sim-kpi-label">Cash After Upfront</span>
          <span class="sim-kpi-val num ${res.cash_after_upfront >= 0 ? '' : 'neg'}">
            ${esc(fmtNum(res.cash_after_upfront, sym))}
          </span>
          <span class="sim-kpi-sub">Upfront required: ${esc(fmtNum(res.upfront_cost, sym))}</span>
        </div>
        <div class="card sim-kpi-card">
          <span class="sim-kpi-label">Post-Move Cash Runway</span>
          <span class="sim-kpi-val num ${res.runway_months_after >= 3 ? 'pos' : res.runway_months_after >= 1.5 ? 'warn' : 'neg'}">
            ${res.runway_months_after.toFixed(1)} mo
          </span>
          <span class="sim-kpi-sub">Debt-to-Inflow: ${Math.round(res.post_debt_to_income * 100)}%</span>
        </div>
      </div>
    `;

    const pillarsHtml = (res.pillars || []).map((p) => {
      const tone = p.score >= 72 ? 'safe' : p.score >= 48 ? 'caution' : 'risky';
      return `
        <div class="sim-pillar-row">
          <div class="sim-pillar-head">
            <span class="sim-pillar-name">${esc(p.name)}</span>
            <span class="sim-pillar-score num tone-${tone}">${p.score}/100</span>
          </div>
          <div class="sim-pillar-track">
            <div class="sim-pillar-bar tone-${tone}" style="width:${Math.max(4, Math.min(100, p.score))}%;"></div>
          </div>
          <div class="sim-pillar-detail">${esc(p.detail)}</div>
        </div>
      `;
    }).join('');

    const leversHtml = (res.levers || []).map((l) => `
      <div class="sim-lever-card">
        <div class="sim-lever-title">${esc(l.title)}</div>
        <div class="sim-lever-val num">${esc(l.value)}</div>
        <div class="sim-lever-desc">${esc(l.explanation)}</div>
      </div>
    `).join('');

    const warningsHtml = (res.warnings || []).length > 0
      ? `
        <div class="card sim-warnings-card">
          <div class="card-header">
            <h3 class="card-title sim-warn-title">${SIM_ICONS.alert} Risk Flags (${res.warnings.length})</h3>
          </div>
          <div class="card-body">
            <ul class="sim-bullet-list warn">
              ${res.warnings.map((w) => `<li>${esc(w)}</li>`).join('')}
            </ul>
          </div>
        </div>
      `
      : '';

    const insightsHtml = `
      <div class="card">
        <div class="card-header">
          <h3 class="card-title">${SIM_ICONS.check} Model Notes &amp; Insights</h3>
        </div>
        <div class="card-body">
          <ul class="sim-bullet-list info">
            ${(res.insights || []).map((i) => `<li>${esc(i)}</li>`).join('')}
          </ul>
        </div>
      </div>
    `;

    return { verdictHero, kpisHtml, pillarsHtml, leversHtml, warningsHtml, insightsHtml };
  }

  function renderResultPhase(root, ctx) {
    const { esc } = ctx;
    const res = simState.result;

    if (!res) {
      root.innerHTML = `
        <div class="card sim-loading-card">
          <div class="boot-spinner"></div>
          <p style="margin:12px 0 0;color:var(--text-muted);">Running 12-month cash-flow &amp; stress simulation...</p>
        </div>
      `;
      return;
    }

    const parts = renderDynamicResultSections(res, esc);
    const sliders = buildWhatIfSliders(res);

    root.innerHTML = `
      <div class="sim-container">
        <div id="sim-verdict-slot">${parts.verdictHero}</div>
        <div id="sim-kpis-slot">${parts.kpisHtml}</div>

        <div class="sim-two-col">
          <div class="card">
            <div class="card-header">
              <div>
                <h3 class="card-title">12-Month Cash Reserves Projection</h3>
                <div class="card-subtitle">Base trajectory vs. downturn stress test with ramp-up lag</div>
              </div>
            </div>
            <div class="card-body" id="sim-chart-slot">
              ${renderTrajectorySvg(res)}
            </div>
          </div>

          <div class="card sim-whatif-card">
            <div class="card-header">
              <div>
                <h3 class="card-title">Live What-If Lab</h3>
                <div class="card-subtitle">Drag sliders to re-score in real time</div>
              </div>
              <span class="badge badge-sky">Interactive</span>
            </div>
            <div class="card-body">
              <div class="sim-sliders-list">
                ${sliders.map((sl) => `
                  <div class="sim-slider-item">
                    <div class="sim-slider-head">
                      <label for="sl-${esc(sl.key)}">${esc(sl.label)}</label>
                      <strong class="num" id="sl-val-${esc(sl.key)}">${esc(sl.format(sl.value))}</strong>
                    </div>
                    <input
                      id="sl-${esc(sl.key)}"
                      class="sim-range"
                      type="range"
                      min="${sl.min}"
                      max="${sl.max}"
                      step="${sl.step}"
                      value="${sl.value}"
                      data-slider-key="${esc(sl.key)}"
                    />
                  </div>
                `).join('')}
              </div>
            </div>
          </div>
        </div>

        <div class="sim-two-col">
          <div class="card">
            <div class="card-header">
              <div>
                <h3 class="card-title">5-Pillar Readiness Breakdown</h3>
                <div class="card-subtitle">Weighted across Cash Flow, Liquidity, Commitment, Stress &amp; Stability</div>
              </div>
            </div>
            <div class="card-body" id="sim-pillars-slot">
              ${parts.pillarsHtml}
            </div>
          </div>

          <div class="card">
            <div class="card-header">
              <div>
                <h3 class="card-title">Safe Ceilings &amp; Actionable Levers</h3>
                <div class="card-subtitle">Concrete targets calculated from your live ledger</div>
              </div>
            </div>
            <div class="card-body">
              <div class="sim-levers-grid" id="sim-levers-slot">
                ${parts.leversHtml}
              </div>
            </div>
          </div>
        </div>

        <div class="sim-two-col" id="sim-notes-slot">
          ${parts.warningsHtml}
          ${parts.insightsHtml}
        </div>
      </div>
    `;

    wireResultButtons(root, ctx);

    // Wire live What-If sliders without recreating the slider elements
    const sliderMap = Object.fromEntries(sliders.map((sl) => [sl.key, sl]));
    root.querySelectorAll('[data-slider-key]').forEach((input) => {
      input.addEventListener('input', () => {
        const key = input.dataset.sliderKey;
        const val = Number(input.value);
        const def = sliderMap[key];
        const lbl = document.getElementById(`sl-val-${key}`);
        if (lbl && def) lbl.textContent = def.format(val);

        if (key === '__stress_drop__') {
          simState.stressDropPct = val;
        } else {
          simState.answers[key] = val;
        }

        clearTimeout(whatIfTimer);
        whatIfTimer = setTimeout(() => {
          runEvaluation(root, ctx, { updateOnlyResultPanel: true });
        }, 90);
      });
    });
  }

  function wireResultButtons(root, ctx) {
    document.getElementById('sim-edit-answers-btn')?.addEventListener('click', () => {
      simState.phase = 'wizard';
      simState.stepIndex = Math.max(0, (simState.questions || []).length - 1);
      renderInto(root, ctx);
    });
    document.getElementById('sim-new-scenario-btn')?.addEventListener('click', () => {
      simState.phase = 'pick';
      simState.result = null;
      renderInto(root, ctx);
    });
  }

  function patchResultDynamicAreas(root, ctx) {
    const res = simState.result;
    if (!res) return;
    const parts = renderDynamicResultSections(res, ctx.esc);
    const setHtml = (id, html) => {
      const el = document.getElementById(id);
      if (el) el.innerHTML = html;
    };
    setHtml('sim-verdict-slot', parts.verdictHero);
    setHtml('sim-kpis-slot', parts.kpisHtml);
    setHtml('sim-chart-slot', renderTrajectorySvg(res));
    setHtml('sim-pillars-slot', parts.pillarsHtml);
    setHtml('sim-levers-slot', parts.leversHtml);
    setHtml('sim-notes-slot', `${parts.warningsHtml}${parts.insightsHtml}`);
    wireResultButtons(root, ctx);
  }

  window.BizzySimulator = {
    render,
    isInteracting,
    refreshSnapshot: (ctx) => ensureSnapshot(ctx, true),
  };
})();
