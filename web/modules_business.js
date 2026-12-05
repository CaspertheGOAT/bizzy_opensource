(() => {
  'use strict';

  const BM = window.BizzyModules;
  if (!BM || !BM.registerModule) return;

  const { mountPaymentPicker, readPaymentPicker, getActiveTab, setActiveTab } = BM;

  function statusBadge(s) {
    const map = {
      active: 'badge-emerald',
      completed: 'badge-emerald',
      paid: 'badge-emerald',
      approved: 'badge-emerald',
      won: 'badge-emerald',
      resolved: 'badge-emerald',
      billed: 'badge-emerald',
      done: 'badge-emerald',
      repaid: 'badge-emerald',
      planning: 'badge-sky',
      in_progress: 'badge-sky',
      review: 'badge-sky',
      proposal: 'badge-sky',
      qualified: 'badge-sky',
      scheduled: 'badge-sky',
      open: 'badge-primary',
      lead: 'badge-primary',
      pending: 'badge-amber',
      waiting: 'badge-amber',
      on_hold: 'badge-amber',
      paused: 'badge-amber',
      negotiation: 'badge-amber',
      draft: 'badge-amber',
      in_maintenance: 'badge-amber',
      unpaid: 'badge-rose',
      urgent: 'badge-rose',
      high: 'badge-rose',
      rejected: 'badge-rose',
      lost: 'badge-rose',
      cancelled: 'badge-muted',
      terminated: 'badge-muted',
      closed: 'badge-muted',
      retired: 'badge-muted',
      disposed: 'badge-muted',
      backlog: 'badge-muted',
      low: 'badge-muted',
      medium: 'badge-sky',
      none: 'badge-muted',
    };
    return `<span class="badge ${map[s] || 'badge-muted'}">${String(s || '').replace(/_/g, ' ')}</span>`;
  }

  // =========================================================================
  // 9. PROJECT MANAGEMENT (projects)
  // =========================================================================

  let pmProjectFilter = 'all';

  async function renderProjects(root, ctx) {
    const overview = await ctx.api('/modules/projects/overview');
    const tab = getActiveTab('projects');
    const k = overview.kpis;
    const projects = overview.projects || [];

    root.innerHTML = `
      <section class="kpi-grid">
        <div class="kpi-card"><span class="kpi-label">Active Projects</span><div class="kpi-value num">${k.active_projects}</div><span class="kpi-meta">${k.total_projects} total · ${k.open_tasks} open task(s)</span></div>
        <div class="kpi-card"><span class="kpi-label">Billed Revenue</span><div class="kpi-value num" style="color:var(--emerald);">${ctx.esc(ctx.formatMoney(k.total_billed_cents))}</div><span class="kpi-meta">Budget pool ${ctx.esc(ctx.formatMoney(k.total_budget_cents))}</span></div>
        <div class="kpi-card"><span class="kpi-label">Project Costs &amp; Net</span><div class="kpi-value num" style="color:${k.net_margin_cents >= 0 ? 'var(--emerald)' : 'var(--rose)'};">${ctx.esc(ctx.formatMoney(k.net_margin_cents))}</div><span class="kpi-meta">Expenses: ${ctx.esc(ctx.formatMoney(k.total_expense_cents))}</span></div>
        <div class="kpi-card"><span class="kpi-label">Unbilled Billable Time</span><div class="kpi-value num">${k.unbilled_hours}h</div><span class="kpi-meta">${ctx.esc(ctx.formatMoney(k.unbilled_amount_cents))} ready to bill</span></div>
      </section>

      <div class="toolbar">
        <div class="sub-tabs">
          <button data-pmtab="projects" class="${tab === 'projects' ? 'active' : ''}">Projects (${projects.length})</button>
          <button data-pmtab="kanban" class="${tab === 'kanban' ? 'active' : ''}">Kanban Tasks (${overview.tasks.length})</button>
          <button data-pmtab="milestones" class="${tab === 'milestones' ? 'active' : ''}">Milestones &amp; Billing (${overview.milestones.length})</button>
          <button data-pmtab="time_exp" class="${tab === 'time_exp' ? 'active' : ''}">Time &amp; Expenses</button>
        </div>
        <div style="display:flex;gap:8px;flex-wrap:wrap;">
          ${tab === 'projects' ? '<button class="btn btn-primary btn-sm" id="pm-new-prj">+ New Project</button>' : ''}
          ${tab === 'kanban' ? `<select class="select" id="pm-prj-filter" style="width:auto;min-width:170px;"><option value="all">All Projects</option>${projects.map((p) => `<option value="${ctx.esc(p.id)}" ${pmProjectFilter === p.id ? 'selected' : ''}>${ctx.esc(p.name)}</option>`).join('')}</select><button class="btn btn-primary btn-sm" id="pm-new-task" ${projects.length === 0 ? 'disabled' : ''}>+ Add Task</button>` : ''}
          ${tab === 'milestones' ? `<button class="btn btn-primary btn-sm" id="pm-new-ms" ${projects.length === 0 ? 'disabled' : ''}>+ Add Milestone</button>` : ''}
          ${tab === 'time_exp' ? `<button class="btn btn-primary btn-sm" id="pm-new-time" ${projects.length === 0 ? 'disabled' : ''}>+ Log Time</button><button class="btn btn-secondary btn-sm" id="pm-new-exp" ${projects.length === 0 ? 'disabled' : ''}>+ Log Expense</button>` : ''}
        </div>
      </div>
      <div id="pm-body"></div>
    `;

    root.querySelectorAll('[data-pmtab]').forEach((b) => {
      b.onclick = () => { setActiveTab('projects', b.dataset.pmtab); renderProjects(root, ctx); };
    });

    const body = document.getElementById('pm-body');

    if (tab === 'projects') {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Project</th><th>Client &amp; Lead</th><th>Progress</th><th class="text-right">Budget</th><th class="text-right">Collected / Cost</th><th class="text-right">Status &amp; Actions</th></tr></thead>
          <tbody>
            ${projects.length === 0
              ? '<tr><td colspan="6"><div class="empty-state"><h3>No projects yet</h3><p>Create your first client or internal project to track milestones, Kanban tasks, time logs, and profit margin.</p></div></td></tr>'
              : projects.map((p) => `
              <tr>
                <td>
                  <strong>${ctx.esc(p.name)}</strong>
                  <div class="num" style="font-size:12px;color:var(--text-muted);">${ctx.esc(p.code)} · ${ctx.esc(p.billing_type)} · ${ctx.esc(p.start_date)}${p.due_date ? ` → ${ctx.esc(p.due_date)}` : ''}</div>
                </td>
                <td><strong>${ctx.esc(p.client_name)}</strong><div style="font-size:12px;color:var(--text-muted);">Lead: ${ctx.esc(p.manager_name)}</div></td>
                <td style="min-width:140px;">
                  <div style="display:flex;justify-content:space-between;font-size:12px;margin-bottom:4px;"><span>${p.tasks_done}/${p.tasks_total} tasks</span><strong class="num">${p.progress_pct}%</strong></div>
                  <div style="height:6px;background:var(--border);border-radius:999px;overflow:hidden;"><div style="height:100%;width:${p.progress_pct}%;background:var(--primary);"></div></div>
                </td>
                <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(p.budget_cents))}</td>
                <td class="text-right num">
                  <div style="color:var(--emerald);font-weight:700;">+${ctx.esc(ctx.formatMoney(p.billed_cents))}</div>
                  <div style="font-size:12px;color:var(--text-muted);">Cost: ${ctx.esc(ctx.formatMoney(p.expense_cents))}</div>
                </td>
                <td class="text-right">
                  <select class="select" style="width:auto;display:inline-block;padding:4px 8px;font-size:12px;" data-prj-st="${ctx.esc(p.id)}">
                    ${['planning', 'active', 'on_hold', 'completed', 'cancelled'].map((s) => `<option value="${s}" ${p.status === s ? 'selected' : ''}>${s.replace('_', ' ')}</option>`).join('')}
                  </select>
                  ${p.unbilled_amount_cents > 0 ? `<button class="btn btn-success btn-sm" data-bill-time="${ctx.esc(p.id)}">Bill ${p.unbilled_hours}h</button>` : ''}
                  <button class="btn btn-danger btn-sm" data-del-prj="${ctx.esc(p.id)}">Delete</button>
                </td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;

      document.getElementById('pm-new-prj')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Create New Project',
          bodyHtml: `
            <form id="pm-prj-form" class="form-grid">
              <div class="form-field full"><label>Project Name</label><input class="input" name="name" required placeholder="e.g. Website Relaunch & SEO" /></div>
              <div class="form-field"><label>Client Name</label><input class="input" name="client_name" placeholder="Client or Internal" /></div>
              <div class="form-field"><label>Project Manager</label><input class="input" name="manager_name" value="${ctx.esc(ctx.state.user?.full_name || '')}" /></div>
              <div class="form-field"><label>Billing Model</label><select class="select" name="billing_type"><option value="fixed">Fixed Price / Milestones</option><option value="hourly">Time &amp; Materials (Hourly)</option><option value="retainer">Retainer</option></select></div>
              <div class="form-field"><label>Budget (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" name="budget" value="0.00" /></div>
              <div class="form-field"><label>Default Hourly Rate (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" name="hourly_rate" value="0.00" /></div>
              <div class="form-field"><label>Start Date</label><input class="input" type="date" name="start_date" value="${ctx.todayIso()}" /></div>
              <div class="form-field"><label>Target Due Date</label><input class="input" type="date" name="due_date" value="${ctx.addDaysIso(30)}" /></div>
              <div class="form-field full"><label>Scope / Notes</label><input class="input" name="notes" placeholder="Key deliverables or remarks" /></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="pm-c">Cancel</button><button class="btn btn-primary" type="submit" form="pm-prj-form">Create Project</button>`,
          onMount: () => {
            document.getElementById('pm-c').onclick = ctx.closeModal;
            document.getElementById('pm-prj-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api('/modules/projects/projects', {
                  method: 'POST',
                  body: JSON.stringify({
                    name: fd.get('name'),
                    client_name: fd.get('client_name'),
                    manager_name: fd.get('manager_name'),
                    billing_type: fd.get('billing_type'),
                    budget_cents: ctx.parseMoneyToCents(fd.get('budget')),
                    hourly_rate_cents: ctx.parseMoneyToCents(fd.get('hourly_rate')),
                    start_date: fd.get('start_date'),
                    due_date: fd.get('due_date'),
                    notes: fd.get('notes'),
                  }),
                });
                ctx.toast('Project created!', 'success');
                ctx.closeModal();
                ctx.state.dashboard = null;
                renderProjects(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });

      body.querySelectorAll('[data-prj-st]').forEach((sel) => {
        sel.onchange = async () => {
          try {
            await ctx.api(`/modules/projects/projects/${sel.dataset.prjSt}/status`, {
              method: 'PUT',
              body: JSON.stringify({ status: sel.value }),
            });
            ctx.toast('Project status updated.', 'success');
            renderProjects(root, ctx);
          } catch (err) { ctx.toast(err.message, 'error'); }
        };
      });

      body.querySelectorAll('[data-bill-time]').forEach((btn) => {
        btn.onclick = () => {
          const p = projects.find((x) => x.id === btn.dataset.billTime);
          if (!p) return;
          ctx.openModal({
            title: `Bill ${p.unbilled_hours}h · ${p.name}`,
            bodyHtml: `<div style="margin-bottom:12px;">Collect payment for unbilled billable hours (${ctx.esc(ctx.formatMoney(p.unbilled_amount_cents))}).</div><div id="pm-bt-pay"></div>`,
            footerHtml: `<button class="btn btn-secondary" id="bt-c">Cancel</button><button class="btn btn-success" id="bt-go">Record Payment</button>`,
            onMount: () => {
              const box = document.getElementById('pm-bt-pay');
              mountPaymentPicker(box, p.unbilled_amount_cents, ctx);
              document.getElementById('bt-c').onclick = ctx.closeModal;
              document.getElementById('bt-go').onclick = async () => {
                try {
                  await ctx.api(`/modules/projects/projects/${p.id}/bill-time`, {
                    method: 'POST',
                    body: JSON.stringify({ payments: readPaymentPicker(box, ctx) }),
                  });
                  ctx.toast('Billable hours collected and posted to ledger!', 'success');
                  ctx.closeModal();
                  ctx.state.dashboard = null;
                  renderProjects(root, ctx);
                } catch (err) { ctx.toast(err.message, 'error'); }
              };
            },
          });
        };
      });

      body.querySelectorAll('[data-del-prj]').forEach((btn) => {
        btn.onclick = async () => {
          if (!confirm('Delete this project and all its tasks/milestones?')) return;
          try {
            await ctx.api(`/modules/projects/projects/${btn.dataset.delPrj}`, { method: 'DELETE' });
            ctx.toast('Project deleted.', 'success');
            renderProjects(root, ctx);
          } catch (err) { ctx.toast(err.message, 'error'); }
        };
      });
    } else if (tab === 'kanban') {
      const filtered = pmProjectFilter === 'all' ? overview.tasks : overview.tasks.filter((t) => t.project_id === pmProjectFilter);
      const cols = [
        { id: 'backlog', label: 'Backlog' },
        { id: 'in_progress', label: 'In Progress' },
        { id: 'review', label: 'In Review' },
        { id: 'done', label: 'Done' },
      ];
      body.innerHTML = `
        <div class="kanban kanban-4">
          ${cols.map((col, idx) => {
            const list = filtered.filter((t) => t.status === col.id);
            const nextCol = cols[idx + 1]?.id;
            const prevCol = cols[idx - 1]?.id;
            return `
              <div class="kanban-col">
                <div class="kanban-col-header"><span>${col.label}</span><span class="badge badge-muted">${list.length}</span></div>
                ${list.length === 0 ? '<div style="font-size:12.5px;color:var(--text-soft);padding:12px 4px;">No tasks</div>' : list.map((t) => `
                  <div class="card" style="padding:12px;margin-bottom:10px;">
                    <div style="display:flex;justify-content:space-between;gap:6px;align-items:flex-start;">
                      <strong style="font-size:13.5px;">${ctx.esc(t.title)}</strong>
                      ${statusBadge(t.priority)}
                    </div>
                    <div style="font-size:12px;color:var(--text-muted);margin-top:6px;">${ctx.esc(t.project_name)} · ${ctx.esc(t.assignee_name || 'Unassigned')}</div>
                    ${t.due_date ? `<div class="num" style="font-size:11.5px;color:var(--text-soft);margin-top:3px;">Due ${ctx.esc(t.due_date)}${t.estimated_hours > 0 ? ` · ${t.estimated_hours}h` : ''}</div>` : ''}
                    <div style="display:flex;gap:6px;margin-top:10px;justify-content:space-between;">
                      <div>
                        ${prevCol ? `<button class="btn btn-ghost btn-sm" data-mv-task="${ctx.esc(t.id)}" data-mv-st="${prevCol}">←</button>` : ''}
                        ${nextCol ? `<button class="btn btn-secondary btn-sm" data-mv-task="${ctx.esc(t.id)}" data-mv-st="${nextCol}">Move →</button>` : ''}
                      </div>
                      <button class="btn btn-ghost btn-sm" data-del-task="${ctx.esc(t.id)}" title="Delete">✕</button>
                    </div>
                  </div>
                `).join('')}
              </div>
            `;
          }).join('')}
        </div>
      `;

      document.getElementById('pm-prj-filter')?.addEventListener('change', (e) => {
        pmProjectFilter = e.target.value;
        renderProjects(root, ctx);
      });

      document.getElementById('pm-new-task')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Add Project Deliverable / Task',
          bodyHtml: `
            <form id="pm-task-form" class="form-grid">
              <div class="form-field full"><label>Project</label><select class="select" name="project_id" required>${projects.map((p) => `<option value="${ctx.esc(p.id)}" ${pmProjectFilter === p.id ? 'selected' : ''}>${ctx.esc(p.name)}</option>`).join('')}</select></div>
              <div class="form-field full"><label>Task Title</label><input class="input" name="title" required placeholder="e.g. Deploy staging database" /></div>
              <div class="form-field"><label>Assignee</label><input class="input" name="assignee_name" value="${ctx.esc(ctx.state.user?.full_name || '')}" /></div>
              <div class="form-field"><label>Priority</label><select class="select" name="priority"><option value="low">Low</option><option value="medium" selected>Medium</option><option value="high">High</option></select></div>
              <div class="form-field"><label>Due Date</label><input class="input" type="date" name="due_date" value="${ctx.addDaysIso(7)}" /></div>
              <div class="form-field"><label>Est. Hours</label><input class="input num" type="number" step="0.5" min="0" name="estimated_hours" value="4" /></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="pt-c">Cancel</button><button class="btn btn-primary" type="submit" form="pm-task-form">Add Task</button>`,
          onMount: () => {
            document.getElementById('pt-c').onclick = ctx.closeModal;
            document.getElementById('pm-task-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api(`/modules/projects/projects/${fd.get('project_id')}/tasks`, {
                  method: 'POST',
                  body: JSON.stringify({
                    title: fd.get('title'),
                    assignee_name: fd.get('assignee_name'),
                    priority: fd.get('priority'),
                    due_date: fd.get('due_date'),
                    estimated_hours: parseFloat(fd.get('estimated_hours') || '0'),
                  }),
                });
                ctx.toast('Task added to project board.', 'success');
                ctx.closeModal();
                renderProjects(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });

      body.querySelectorAll('[data-mv-task]').forEach((b) => {
        b.onclick = async () => {
          try {
            await ctx.api(`/modules/projects/tasks/${b.dataset.mvTask}/status`, {
              method: 'PUT',
              body: JSON.stringify({ status: b.dataset.mvSt }),
            });
            renderProjects(root, ctx);
          } catch (err) { ctx.toast(err.message, 'error'); }
        };
      });
      body.querySelectorAll('[data-del-task]').forEach((b) => {
        b.onclick = async () => {
          await ctx.api(`/modules/projects/tasks/${b.dataset.delTask}`, { method: 'DELETE' });
          renderProjects(root, ctx);
        };
      });
    } else if (tab === 'milestones') {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Project &amp; Milestone</th><th>Due Date</th><th>Status</th><th class="text-right">Value</th><th class="text-right">Collected</th><th class="text-right">Actions</th></tr></thead>
          <tbody>
            ${overview.milestones.length === 0
              ? '<tr><td colspan="6"><div class="empty-state"><p>No milestones yet. Add billing milestones to track deliverables and collect payments.</p></div></td></tr>'
              : overview.milestones.map((m) => `
              <tr>
                <td><strong>${ctx.esc(m.title)}</strong><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(m.project_name)}</div></td>
                <td class="num">${ctx.esc(m.due_date || '—')}</td>
                <td>${statusBadge(m.status)} ${m.invoice_id ? '<span class="badge badge-sky">Invoiced</span>' : ''}</td>
                <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(m.amount_cents))}</td>
                <td class="text-right num" style="color:var(--emerald);font-weight:700;">${ctx.esc(ctx.formatMoney(m.paid_cents))}</td>
                <td class="text-right">
                  ${m.status !== 'billed' && !m.invoice_id && m.amount_cents > 0 ? `<button class="btn btn-secondary btn-sm" data-inv-ms="${ctx.esc(m.id)}">Create Invoice</button>` : ''}
                  ${m.paid_cents < m.amount_cents || m.status !== 'billed' ? `<button class="btn btn-success btn-sm" data-pay-ms="${ctx.esc(m.id)}">Collect Payment</button>` : '<span style="font-size:12px;color:var(--text-soft);">Settled</span>'}
                </td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;

      document.getElementById('pm-new-ms')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Add Project Milestone',
          bodyHtml: `
            <form id="pm-ms-form" class="form-grid">
              <div class="form-field full"><label>Project</label><select class="select" name="project_id" required>${projects.map((p) => `<option value="${ctx.esc(p.id)}">${ctx.esc(p.name)}</option>`).join('')}</select></div>
              <div class="form-field full"><label>Milestone Title</label><input class="input" name="title" required placeholder="e.g. Phase 1 Prototype Approval" /></div>
              <div class="form-field"><label>Billable Value (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0" name="amount" required value="0.00" /></div>
              <div class="form-field"><label>Due Date</label><input class="input" type="date" name="due_date" value="${ctx.addDaysIso(14)}" /></div>
              <div class="form-field full"><label>Notes</label><input class="input" name="notes" /></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="ms-c">Cancel</button><button class="btn btn-primary" type="submit" form="pm-ms-form">Save Milestone</button>`,
          onMount: () => {
            document.getElementById('ms-c').onclick = ctx.closeModal;
            document.getElementById('pm-ms-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api(`/modules/projects/projects/${fd.get('project_id')}/milestones`, {
                  method: 'POST',
                  body: JSON.stringify({
                    title: fd.get('title'),
                    amount_cents: ctx.parseMoneyToCents(fd.get('amount')),
                    due_date: fd.get('due_date'),
                    notes: fd.get('notes'),
                  }),
                });
                ctx.toast('Milestone added.', 'success');
                ctx.closeModal();
                renderProjects(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });

      body.querySelectorAll('[data-inv-ms]').forEach((b) => {
        b.onclick = async () => {
          try {
            const inv = await ctx.api(`/modules/projects/milestones/${b.dataset.invMs}/invoice`, { method: 'POST' });
            ctx.toast(`Invoice ${inv.invoice_number} created!`, 'success');
            renderProjects(root, ctx);
          } catch (err) { ctx.toast(err.message, 'error'); }
        };
      });

      body.querySelectorAll('[data-pay-ms]').forEach((b) => {
        b.onclick = () => {
          const m = overview.milestones.find((x) => x.id === b.dataset.payMs);
          if (!m) return;
          const rem = Math.max(0, m.amount_cents - m.paid_cents);
          ctx.openModal({
            title: `Collect Milestone · ${m.title}`,
            bodyHtml: `<div id="ms-pay-box"></div>`,
            footerHtml: `<button class="btn btn-secondary" id="msp-c">Cancel</button><button class="btn btn-success" id="msp-go">Collect Payment</button>`,
            onMount: () => {
              const box = document.getElementById('ms-pay-box');
              mountPaymentPicker(box, rem, ctx, { allowPartial: true, initialCents: rem });
              document.getElementById('msp-c').onclick = ctx.closeModal;
              document.getElementById('msp-go').onclick = async () => {
                try {
                  await ctx.api(`/modules/projects/milestones/${m.id}/collect`, {
                    method: 'POST',
                    body: JSON.stringify({ payments: readPaymentPicker(box, ctx) }),
                  });
                  ctx.toast('Milestone payment recorded!', 'success');
                  ctx.closeModal();
                  ctx.state.dashboard = null;
                  renderProjects(root, ctx);
                } catch (err) { ctx.toast(err.message, 'error'); }
              };
            },
          });
        };
      });
    } else {
      body.innerHTML = `
        <div class="grid-2">
          <div class="card">
            <div class="card-header"><h3>Time Logs (${overview.time_logs.length})</h3></div>
            <div class="table-wrap"><table>
              <thead><tr><th>Date &amp; Member</th><th>Project</th><th class="text-right">Hours</th><th class="text-right">Value</th></tr></thead>
              <tbody>
                ${overview.time_logs.length === 0 ? '<tr><td colspan="4"><div class="empty-state"><p>No time logged yet.</p></div></td></tr>' : overview.time_logs.map((l) => `
                  <tr>
                    <td><strong class="num">${ctx.esc(l.log_date)}</strong><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(l.member_name)} · ${ctx.esc(l.description || 'Work log')}</div></td>
                    <td>${ctx.esc(l.project_name)}<div>${l.billed ? '<span class="badge badge-emerald">Billed</span>' : l.billable ? '<span class="badge badge-amber">Unbilled</span>' : '<span class="badge badge-muted">Non-billable</span>'}</div></td>
                    <td class="text-right num">${l.hours}h</td>
                    <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(l.amount_cents))}</td>
                  </tr>`).join('')}
              </tbody>
            </table></div>
          </div>
          <div class="card">
            <div class="card-header"><h3>Project Expenses (${overview.expenses.length})</h3></div>
            <div class="table-wrap"><table>
              <thead><tr><th>Date &amp; Item</th><th>Project</th><th>Account</th><th class="text-right">Amount</th></tr></thead>
              <tbody>
                ${overview.expenses.length === 0 ? '<tr><td colspan="4"><div class="empty-state"><p>No project expenses yet.</p></div></td></tr>' : overview.expenses.map((x) => `
                  <tr>
                    <td><strong class="num">${ctx.esc(x.expense_date)}</strong><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(x.description)}</div></td>
                    <td>${ctx.esc(x.project_name)}</td>
                    <td><span class="badge badge-muted">${ctx.esc(x.account)}</span></td>
                    <td class="text-right num" style="color:var(--rose);font-weight:700;">${ctx.esc(ctx.formatMoney(x.amount_cents))}</td>
                  </tr>`).join('')}
              </tbody>
            </table></div>
          </div>
        </div>
      `;

      document.getElementById('pm-new-time')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Log Project Time',
          bodyHtml: `
            <form id="pm-time-form" class="form-grid">
              <div class="form-field full"><label>Project</label><select class="select" name="project_id" required>${projects.map((p) => `<option value="${ctx.esc(p.id)}">${ctx.esc(p.name)} (${ctx.esc(ctx.formatMoney(p.hourly_rate_cents))}/hr)</option>`).join('')}</select></div>
              <div class="form-field"><label>Team Member</label><input class="input" name="member_name" value="${ctx.esc(ctx.state.user?.full_name || '')}" required /></div>
              <div class="form-field"><label>Date</label><input class="input" type="date" name="log_date" value="${ctx.todayIso()}" /></div>
              <div class="form-field"><label>Hours Worked</label><input class="input num" type="number" step="0.25" min="0.25" name="hours" required value="2" /></div>
              <div class="form-field"><label>Billable?</label><select class="select" name="billable"><option value="1">Yes — Billable</option><option value="0">No — Internal</option></select></div>
              <div class="form-field full"><label>Work Description</label><input class="input" name="description" placeholder="What was accomplished?" /></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="tl-c">Cancel</button><button class="btn btn-primary" type="submit" form="pm-time-form">Save Time Log</button>`,
          onMount: () => {
            document.getElementById('tl-c').onclick = ctx.closeModal;
            document.getElementById('pm-time-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api(`/modules/projects/projects/${fd.get('project_id')}/time-logs`, {
                  method: 'POST',
                  body: JSON.stringify({
                    member_name: fd.get('member_name'),
                    log_date: fd.get('log_date'),
                    hours: parseFloat(fd.get('hours')),
                    billable: fd.get('billable') === '1',
                    description: fd.get('description'),
                  }),
                });
                ctx.toast('Time entry logged.', 'success');
                ctx.closeModal();
                renderProjects(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });

      document.getElementById('pm-new-exp')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Log Project Expense (Books to Ledger)',
          bodyHtml: `
            <form id="pm-exp-form" class="form-grid">
              <div class="form-field full"><label>Project</label><select class="select" name="project_id" required>${projects.map((p) => `<option value="${ctx.esc(p.id)}">${ctx.esc(p.name)}</option>`).join('')}</select></div>
              <div class="form-field"><label>Category</label><input class="input" name="category" value="Project Expense" /></div>
              <div class="form-field"><label>Paid From Account</label><select class="select" name="account"><option value="Bank">Bank</option><option value="Mpesa">M-Pesa</option><option value="Cash">Cash</option></select></div>
              <div class="form-field full"><label>Description</label><input class="input" name="description" required placeholder="e.g. Subcontractor invoice or software license" /></div>
              <div class="form-field"><label>Amount (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0.01" name="amount" required /></div>
              <div class="form-field"><label>Date</label><input class="input" type="date" name="expense_date" value="${ctx.todayIso()}" /></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="ex-c">Cancel</button><button class="btn btn-primary" type="submit" form="pm-exp-form">Book Expense</button>`,
          onMount: () => {
            document.getElementById('ex-c').onclick = ctx.closeModal;
            document.getElementById('pm-exp-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api(`/modules/projects/projects/${fd.get('project_id')}/expenses`, {
                  method: 'POST',
                  body: JSON.stringify({
                    category: fd.get('category'),
                    account: fd.get('account'),
                    description: fd.get('description'),
                    amount_cents: ctx.parseMoneyToCents(fd.get('amount')),
                    expense_date: fd.get('expense_date'),
                  }),
                });
                ctx.toast('Project expense booked to ledger!', 'success');
                ctx.closeModal();
                ctx.state.dashboard = null;
                renderProjects(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });
    }
  }

  // =========================================================================
  // 10. HR & PAYROLL (hr_payroll)
  // =========================================================================

  function openPayslipModal(run, slip, ctx) {
    if (window.BizzyDocStudio) {
      window.BizzyDocStudio.openDocumentPrintModal('payslip', { run, slip }, ctx, {
        title: `Payslip · ${slip.employee_name} (${run.pay_period})`,
      });
      return;
    }
    const s = ctx.state.settings;
    ctx.openModal({
      title: `Payslip · ${slip.employee_name} (${run.pay_period})`,
      bodyHtml: `
        <div class="invoice-sheet" style="padding:24px;">
          <div class="invoice-sheet-header" style="padding-bottom:14px;margin-bottom:16px;">
            <div class="invoice-brand-row">
              <img src="${ctx.esc(ctx.businessLogoSrc())}" alt="" class="brand-logo ${ctx.hasCustomLogo() ? 'is-custom' : ''}" />
              <div><h2 style="margin:0;font-size:18px;">${ctx.esc(s.company_name)}</h2><div style="font-size:12px;color:#475569;">PAYSLIP · ${ctx.esc(run.pay_period)}</div></div>
            </div>
            <div style="text-align:right;" class="num">
              <div style="font-weight:800;color:#0284c7;">${ctx.esc(run.run_code)}</div>
              <div style="font-size:12px;color:#64748b;">Pay Date: ${ctx.esc(run.pay_date)}</div>
            </div>
          </div>
          <div style="margin-bottom:14px;font-size:13px;">
            <strong>${ctx.esc(slip.employee_name)}</strong> · ${ctx.esc(slip.role_title)} (${ctx.esc(slip.department)})<br/>
            Payout via <strong>${ctx.esc(slip.payout_account)}</strong> ${slip.payout_details ? `(${ctx.esc(slip.payout_details)})` : ''}
          </div>
          <table>
            <thead><tr><th>Component</th><th class="text-right">Amount</th></tr></thead>
            <tbody>
              <tr><td>Basic Salary</td><td class="text-right num">${ctx.esc(ctx.formatMoney(slip.base_salary_cents))}</td></tr>
              <tr><td>Allowances</td><td class="text-right num">${ctx.esc(ctx.formatMoney(slip.allowances_cents))}</td></tr>
              <tr><td><strong>Gross Pay</strong></td><td class="text-right num"><strong>${ctx.esc(ctx.formatMoney(slip.gross_cents))}</strong></td></tr>
              <tr><td>PAYE / Statutory Tax</td><td class="text-right num" style="color:#e11d48;">-${ctx.esc(ctx.formatMoney(slip.tax_deduction_cents))}</td></tr>
              <tr><td>Other Deductions</td><td class="text-right num" style="color:#e11d48;">-${ctx.esc(ctx.formatMoney(slip.other_deduction_cents))}</td></tr>
              <tr><td>Salary Advance Recovery</td><td class="text-right num" style="color:#e11d48;">-${ctx.esc(ctx.formatMoney(slip.advance_deduction_cents))}</td></tr>
            </tbody>
          </table>
          <div class="invoice-totals-box num">
            <div class="invoice-totals-row grand"><span>Net Take-Home Pay</span><span>${ctx.esc(ctx.formatMoney(slip.net_pay_cents))}</span></div>
          </div>
        </div>
      `,
      footerHtml: `<button class="btn btn-secondary" id="ps-close">Close</button><button class="btn btn-primary" id="ps-print">Print Payslip</button>`,
      onMount: () => {
        document.getElementById('ps-close').onclick = ctx.closeModal;
        document.getElementById('ps-print').onclick = () => window.print();
      },
    });
  }

  async function renderHrPayroll(root, ctx) {
    const overview = await ctx.api('/modules/hr_payroll/overview');
    const tab = getActiveTab('hr_payroll');
    const k = overview.kpis;
    const employees = overview.employees || [];

    root.innerHTML = `
      <section class="kpi-grid">
        <div class="kpi-card"><span class="kpi-label">Active Staff</span><div class="kpi-value num">${k.active_employees}</div><span class="kpi-meta">${k.total_employees} in directory</span></div>
        <div class="kpi-card"><span class="kpi-label">Monthly Net Payroll</span><div class="kpi-value num">${ctx.esc(ctx.formatMoney(k.monthly_commitment_cents))}</div><span class="kpi-meta">Recurring monthly commitment</span></div>
        <div class="kpi-card"><span class="kpi-label">Open Salary Advances</span><div class="kpi-value num" style="color:${k.open_advances_cents > 0 ? 'var(--amber)' : 'var(--emerald)'};">${ctx.esc(ctx.formatMoney(k.open_advances_cents))}</div><span class="kpi-meta">Auto-deducted on next run</span></div>
        <div class="kpi-card"><span class="kpi-label">Pending Leave / Paid</span><div class="kpi-value num">${k.pending_leave}</div><span class="kpi-meta">Disbursed: ${ctx.esc(ctx.formatMoney(k.total_paid_payroll_cents))}</span></div>
      </section>

      <div class="toolbar">
        <div class="sub-tabs">
          <button data-hrtab="payroll" class="${tab === 'payroll' ? 'active' : ''}">Payroll Runs (${overview.payroll_runs.length})</button>
          <button data-hrtab="employees" class="${tab === 'employees' ? 'active' : ''}">Employees (${employees.length})</button>
          <button data-hrtab="leave" class="${tab === 'leave' ? 'active' : ''}">Leave Requests (${overview.leave_requests.length})</button>
          <button data-hrtab="advances" class="${tab === 'advances' ? 'active' : ''}">Salary Advances (${overview.advances.length})</button>
        </div>
        <div>
          ${tab === 'payroll' ? `<button class="btn btn-primary btn-sm" id="hr-new-run" ${employees.length === 0 ? 'disabled' : ''}>+ Generate Payroll Run</button>` : ''}
          ${tab === 'employees' ? '<button class="btn btn-primary btn-sm" id="hr-new-emp">+ Add Employee</button>' : ''}
          ${tab === 'leave' ? `<button class="btn btn-primary btn-sm" id="hr-new-leave" ${employees.length === 0 ? 'disabled' : ''}>+ Log Leave Request</button>` : ''}
          ${tab === 'advances' ? `<button class="btn btn-primary btn-sm" id="hr-new-adv" ${employees.length === 0 ? 'disabled' : ''}>+ Issue Salary Advance</button>` : ''}
        </div>
      </div>
      <div id="hr-body"></div>
    `;

    root.querySelectorAll('[data-hrtab]').forEach((b) => {
      b.onclick = () => { setActiveTab('hr_payroll', b.dataset.hrtab); renderHrPayroll(root, ctx); };
    });

    const body = document.getElementById('hr-body');
    if (tab === 'payroll') {
      body.innerHTML = overview.payroll_runs.length === 0
        ? '<div class="card"><div class="empty-state"><h3>No payroll runs yet</h3><p>Click <strong>+ Generate Payroll Run</strong> to compute payslips, deduct open advances, and disburse salaries atomically.</p></div></div>'
        : overview.payroll_runs.map((run) => `
          <div class="card" style="margin-bottom:14px;">
            <div class="card-header" style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:10px;">
              <div>
                <strong>${ctx.esc(run.run_code)} · Period ${ctx.esc(run.pay_period)}</strong> ${statusBadge(run.status)}
                <div class="num" style="font-size:12px;color:var(--text-muted);">Pay date: ${ctx.esc(run.pay_date)} · ${run.employee_count} staff · Gross ${ctx.esc(ctx.formatMoney(run.total_gross_cents))} · Advances -${ctx.esc(ctx.formatMoney(run.total_advances_cents))} · Net <strong>${ctx.esc(ctx.formatMoney(run.total_net_cents))}</strong></div>
              </div>
              <div>
                ${run.status === 'draft' ? `<button class="btn btn-success btn-sm" data-pay-run="${ctx.esc(run.id)}">Disburse Payroll to Ledger</button>` : `<span class="badge badge-emerald">Disbursed</span>`}
              </div>
            </div>
            <div class="table-wrap"><table>
              <thead><tr><th>Employee</th><th>Channel</th><th class="text-right">Gross</th><th class="text-right">Deductions</th><th class="text-right">Advance</th><th class="text-right">Net Pay</th><th class="text-right">Slip</th></tr></thead>
              <tbody>
                ${run.payslips.map((s) => `
                  <tr>
                    <td><strong>${ctx.esc(s.employee_name)}</strong><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(s.role_title)} · ${ctx.esc(s.department)}</div></td>
                    <td><span class="badge badge-muted">${ctx.esc(s.payout_account)}</span> <span style="font-size:12px;color:var(--text-muted);">${ctx.esc(s.payout_details)}</span></td>
                    <td class="text-right num">${ctx.esc(ctx.formatMoney(s.gross_cents))}</td>
                    <td class="text-right num" style="color:var(--rose);">-${ctx.esc(ctx.formatMoney(s.tax_deduction_cents + s.other_deduction_cents))}</td>
                    <td class="text-right num" style="color:var(--amber);">-${ctx.esc(ctx.formatMoney(s.advance_deduction_cents))}</td>
                    <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(s.net_pay_cents))}</td>
                    <td class="text-right"><button class="btn btn-secondary btn-sm" data-view-slip="${ctx.esc(run.id)}|${ctx.esc(s.id)}">Payslip</button></td>
                  </tr>`).join('')}
              </tbody>
            </table></div>
          </div>
        `).join('');

      document.getElementById('hr-new-run')?.addEventListener('click', () => {
        const ym = ctx.todayIso().slice(0, 7);
        ctx.openModal({
          title: 'Generate Monthly Payroll Run',
          bodyHtml: `
            <form id="hr-run-form" class="form-grid">
              <div class="form-field"><label>Pay Period (YYYY-MM)</label><input class="input num" name="pay_period" value="${ym}" required /></div>
              <div class="form-field"><label>Pay Date</label><input class="input" type="date" name="pay_date" value="${ctx.todayIso()}" required /></div>
              <div class="form-field full"><label><input type="checkbox" name="deduct_advances" checked /> Automatically recover open salary advances</label></div>
              <div class="form-field full"><label>Notes</label><input class="input" name="notes" placeholder="e.g. December monthly payroll" /></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="hrr-c">Cancel</button><button class="btn btn-primary" type="submit" form="hr-run-form">Generate Draft Run</button>`,
          onMount: () => {
            document.getElementById('hrr-c').onclick = ctx.closeModal;
            document.getElementById('hr-run-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api('/modules/hr_payroll/payroll-runs', {
                  method: 'POST',
                  body: JSON.stringify({
                    pay_period: fd.get('pay_period'),
                    pay_date: fd.get('pay_date'),
                    deduct_advances: fd.get('deduct_advances') === 'on',
                    notes: fd.get('notes'),
                  }),
                });
                ctx.toast('Payroll run generated! Review payslips and click Disburse when ready.', 'success');
                ctx.closeModal();
                renderHrPayroll(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });

      body.querySelectorAll('[data-pay-run]').forEach((b) => {
        b.onclick = async () => {
          if (!confirm('Disburse this payroll run? Expense transactions will be posted per payout account (Cash/M-Pesa/Bank) and recovered advances marked repaid.')) return;
          try {
            await ctx.api(`/modules/hr_payroll/payroll-runs/${b.dataset.payRun}/pay`, { method: 'POST' });
            ctx.toast('Payroll disbursed and booked to ledger!', 'success');
            ctx.state.dashboard = null;
            renderHrPayroll(root, ctx);
          } catch (err) { ctx.toast(err.message, 'error'); }
        };
      });

      body.querySelectorAll('[data-view-slip]').forEach((b) => {
        b.onclick = () => {
          const [rid, sid] = b.dataset.viewSlip.split('|');
          const run = overview.payroll_runs.find((r) => r.id === rid);
          const slip = run?.payslips.find((s) => s.id === sid);
          if (run && slip) openPayslipModal(run, slip, ctx);
        };
      });
    } else if (tab === 'employees') {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Employee</th><th>Dept &amp; Type</th><th>Payout Channel</th><th class="text-right">Base + Allow</th><th class="text-right">Net Monthly</th><th class="text-right">Actions</th></tr></thead>
          <tbody>
            ${employees.length === 0 ? '<tr><td colspan="6"><div class="empty-state"><p>No employees added yet.</p></div></td></tr>' : employees.map((e) => `
              <tr>
                <td><strong>${ctx.esc(e.full_name)}</strong> ${statusBadge(e.status)}<div style="font-size:12px;color:var(--text-muted);">${ctx.esc(e.emp_code)} · ${ctx.esc(e.role_title)}</div></td>
                <td>${ctx.esc(e.department)}<div style="font-size:12px;color:var(--text-muted);">${ctx.esc(e.employment_type.replace('_', ' '))}</div></td>
                <td><span class="badge badge-muted">${ctx.esc(e.payout_account)}</span><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(e.payout_details || e.phone)}</div></td>
                <td class="text-right num">${ctx.esc(ctx.formatMoney(e.base_salary_cents + e.allowances_cents))}</td>
                <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(e.net_monthly_cents))}</td>
                <td class="text-right"><button class="btn btn-danger btn-sm" data-del-emp="${ctx.esc(e.id)}">Remove</button></td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;

      document.getElementById('hr-new-emp')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Add Employee',
          bodyHtml: `
            <form id="hr-emp-form" class="form-grid">
              <div class="form-field"><label>Full Name</label><input class="input" name="full_name" required /></div>
              <div class="form-field"><label>Role / Title</label><input class="input" name="role_title" required placeholder="e.g. Store Supervisor" /></div>
              <div class="form-field"><label>Department</label><input class="input" name="department" value="Operations" /></div>
              <div class="form-field"><label>Type</label><select class="select" name="employment_type"><option value="full_time">Full-Time</option><option value="part_time">Part-Time</option><option value="contractor">Contractor</option></select></div>
              <div class="form-field"><label>Base Salary (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" name="base_salary" required /></div>
              <div class="form-field"><label>Allowances</label><input class="input num" type="number" step="0.01" name="allowances" value="0.00" /></div>
              <div class="form-field"><label>Tax Deduction</label><input class="input num" type="number" step="0.01" name="tax_deduction" value="0.00" /></div>
              <div class="form-field"><label>Other Deductions</label><input class="input num" type="number" step="0.01" name="other_deduction" value="0.00" /></div>
              <div class="form-field"><label>Payout Account</label><select class="select" name="payout_account"><option value="Bank">Bank</option><option value="Mpesa">M-Pesa</option><option value="Cash">Cash</option></select></div>
              <div class="form-field"><label>Account / Phone Details</label><input class="input" name="payout_details" placeholder="Bank Acc or M-Pesa number" /></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="hre-c">Cancel</button><button class="btn btn-primary" type="submit" form="hr-emp-form">Add Employee</button>`,
          onMount: () => {
            document.getElementById('hre-c').onclick = ctx.closeModal;
            document.getElementById('hr-emp-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api('/modules/hr_payroll/employees', {
                  method: 'POST',
                  body: JSON.stringify({
                    full_name: fd.get('full_name'),
                    role_title: fd.get('role_title'),
                    department: fd.get('department'),
                    employment_type: fd.get('employment_type'),
                    base_salary_cents: ctx.parseMoneyToCents(fd.get('base_salary')),
                    allowances_cents: ctx.parseMoneyToCents(fd.get('allowances')),
                    tax_deduction_cents: ctx.parseMoneyToCents(fd.get('tax_deduction')),
                    other_deduction_cents: ctx.parseMoneyToCents(fd.get('other_deduction')),
                    payout_account: fd.get('payout_account'),
                    payout_details: fd.get('payout_details'),
                  }),
                });
                ctx.toast('Employee added to directory!', 'success');
                ctx.closeModal();
                renderHrPayroll(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });

      body.querySelectorAll('[data-del-emp]').forEach((b) => {
        b.onclick = async () => {
          if (!confirm('Remove this employee from the directory?')) return;
          await ctx.api(`/modules/hr_payroll/employees/${b.dataset.delEmp}`, { method: 'DELETE' });
          renderHrPayroll(root, ctx);
        };
      });
    } else if (tab === 'leave') {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Employee</th><th>Type</th><th>Dates</th><th>Days</th><th>Status</th><th class="text-right">Actions</th></tr></thead>
          <tbody>
            ${overview.leave_requests.length === 0 ? '<tr><td colspan="6"><div class="empty-state"><p>No leave requests logged.</p></div></td></tr>' : overview.leave_requests.map((l) => `
              <tr>
                <td><strong>${ctx.esc(l.employee_name)}</strong><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(l.reason)}</div></td>
                <td>${ctx.esc(l.leave_type)}</td>
                <td class="num">${ctx.esc(l.start_date)} → ${ctx.esc(l.end_date)}</td>
                <td class="num">${l.days}</td>
                <td>${statusBadge(l.status)}</td>
                <td class="text-right">
                  ${l.status === 'pending' ? `<button class="btn btn-success btn-sm" data-lv="${ctx.esc(l.id)}" data-lvst="approved">Approve</button> <button class="btn btn-danger btn-sm" data-lv="${ctx.esc(l.id)}" data-lvst="rejected">Reject</button>` : '—'}
                </td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;

      document.getElementById('hr-new-leave')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Log Leave Request',
          bodyHtml: `
            <form id="hr-lv-form" class="form-grid">
              <div class="form-field full"><label>Employee</label><select class="select" name="employee_id" required>${employees.map((e) => `<option value="${ctx.esc(e.id)}">${ctx.esc(e.full_name)}</option>`).join('')}</select></div>
              <div class="form-field"><label>Leave Type</label><select class="select" name="leave_type"><option value="annual">Annual</option><option value="sick">Sick</option><option value="unpaid">Unpaid</option><option value="maternity">Maternity/Paternity</option><option value="other">Other</option></select></div>
              <div class="form-field"><label>Days</label><input class="input num" type="number" min="1" name="days" value="2" /></div>
              <div class="form-field"><label>Start Date</label><input class="input" type="date" name="start_date" value="${ctx.todayIso()}" required /></div>
              <div class="form-field"><label>End Date</label><input class="input" type="date" name="end_date" value="${ctx.addDaysIso(2)}" required /></div>
              <div class="form-field full"><label>Reason</label><input class="input" name="reason" /></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="hlv-c">Cancel</button><button class="btn btn-primary" type="submit" form="hr-lv-form">Submit</button>`,
          onMount: () => {
            document.getElementById('hlv-c').onclick = ctx.closeModal;
            document.getElementById('hr-lv-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api('/modules/hr_payroll/leave', {
                  method: 'POST',
                  body: JSON.stringify({
                    employee_id: fd.get('employee_id'),
                    leave_type: fd.get('leave_type'),
                    days: parseInt(fd.get('days') || '1', 10),
                    start_date: fd.get('start_date'),
                    end_date: fd.get('end_date'),
                    reason: fd.get('reason'),
                  }),
                });
                ctx.toast('Leave request logged.', 'success');
                ctx.closeModal();
                renderHrPayroll(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });

      body.querySelectorAll('[data-lv]').forEach((b) => {
        b.onclick = async () => {
          await ctx.api(`/modules/hr_payroll/leave/${b.dataset.lv}/status`, {
            method: 'PUT',
            body: JSON.stringify({ status: b.dataset.lvst }),
          });
          ctx.toast(`Leave request ${b.dataset.lvst}.`, 'success');
          renderHrPayroll(root, ctx);
        };
      });
    } else {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Employee</th><th>Date &amp; Account</th><th>Status</th><th class="text-right">Issued</th><th class="text-right">Repaid</th><th class="text-right">Balance</th></tr></thead>
          <tbody>
            ${overview.advances.length === 0 ? '<tr><td colspan="6"><div class="empty-state"><p>No salary advances issued.</p></div></td></tr>' : overview.advances.map((a) => `
              <tr>
                <td><strong>${ctx.esc(a.employee_name)}</strong><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(a.notes)}</div></td>
                <td class="num">${ctx.esc(a.advance_date)} · <span class="badge badge-muted">${ctx.esc(a.account)}</span></td>
                <td>${statusBadge(a.status)}</td>
                <td class="text-right num">${ctx.esc(ctx.formatMoney(a.amount_cents))}</td>
                <td class="text-right num" style="color:var(--emerald);">${ctx.esc(ctx.formatMoney(a.repaid_cents))}</td>
                <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(a.balance_cents))}</td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;

      document.getElementById('hr-new-adv')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Issue Salary Advance (Books Expense Now)',
          bodyHtml: `
            <form id="hr-adv-form" class="form-grid">
              <div class="form-field full"><label>Employee</label><select class="select" name="employee_id" required>${employees.map((e) => `<option value="${ctx.esc(e.id)}">${ctx.esc(e.full_name)}</option>`).join('')}</select></div>
              <div class="form-field"><label>Amount (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0.01" name="amount" required /></div>
              <div class="form-field"><label>Disburse From</label><select class="select" name="account"><option value="Mpesa">M-Pesa</option><option value="Cash">Cash</option><option value="Bank">Bank</option></select></div>
              <div class="form-field full"><label>Notes</label><input class="input" name="notes" placeholder="Auto-recovered on next payroll run" /></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="hadv-c">Cancel</button><button class="btn btn-primary" type="submit" form="hr-adv-form">Issue Advance</button>`,
          onMount: () => {
            document.getElementById('hadv-c').onclick = ctx.closeModal;
            document.getElementById('hr-adv-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api('/modules/hr_payroll/advances', {
                  method: 'POST',
                  body: JSON.stringify({
                    employee_id: fd.get('employee_id'),
                    amount_cents: ctx.parseMoneyToCents(fd.get('amount')),
                    account: fd.get('account'),
                    notes: fd.get('notes'),
                  }),
                });
                ctx.toast('Salary advance disbursed!', 'success');
                ctx.closeModal();
                ctx.state.dashboard = null;
                renderHrPayroll(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });
    }
  }

  // =========================================================================
  // 11. SALES CRM & DEAL PIPELINE (crm_pipeline)
  // =========================================================================

  async function renderCrmPipeline(root, ctx) {
    const overview = await ctx.api('/modules/crm_pipeline/overview');
    const tab = getActiveTab('crm_pipeline');
    const k = overview.kpis;
    const deals = overview.deals || [];

    root.innerHTML = `
      <section class="kpi-grid">
        <div class="kpi-card"><span class="kpi-label">Open Pipeline</span><div class="kpi-value num">${ctx.esc(ctx.formatMoney(k.pipeline_value_cents))}</div><span class="kpi-meta">${k.open_deals} active deal(s)</span></div>
        <div class="kpi-card"><span class="kpi-label">Weighted Forecast</span><div class="kpi-value num" style="color:var(--primary);">${ctx.esc(ctx.formatMoney(k.weighted_forecast_cents))}</div><span class="kpi-meta">Probability-adjusted revenue</span></div>
        <div class="kpi-card"><span class="kpi-label">Won Revenue</span><div class="kpi-value num" style="color:var(--emerald);">${ctx.esc(ctx.formatMoney(k.won_revenue_cents))}</div><span class="kpi-meta">${k.won_deals} won · ${k.win_rate_pct}% win rate</span></div>
        <div class="kpi-card"><span class="kpi-label">Follow-Up Actions</span><div class="kpi-value num">${k.pending_activities}</div><span class="kpi-meta">Scheduled calls, demos &amp; emails</span></div>
      </section>

      <div class="toolbar">
        <div class="sub-tabs">
          <button data-crmtab="pipeline" class="${tab === 'pipeline' ? 'active' : ''}">Deal Pipeline</button>
          <button data-crmtab="deals" class="${tab === 'deals' ? 'active' : ''}">All Deals (${deals.length})</button>
          <button data-crmtab="activities" class="${tab === 'activities' ? 'active' : ''}">Follow-Ups (${overview.activities.length})</button>
        </div>
        <div>
          ${tab === 'activities' ? `<button class="btn btn-primary btn-sm" id="crm-new-act" ${deals.length === 0 ? 'disabled' : ''}>+ Log Follow-Up</button>` : '<button class="btn btn-primary btn-sm" id="crm-new-deal">+ New Deal</button>'}
        </div>
      </div>
      <div id="crm-body"></div>
    `;

    root.querySelectorAll('[data-crmtab]').forEach((b) => {
      b.onclick = () => { setActiveTab('crm_pipeline', b.dataset.crmtab); renderCrmPipeline(root, ctx); };
    });

    const openNewDealModal = () => {
      ctx.openModal({
        title: 'Create Sales Deal',
        bodyHtml: `
          <form id="crm-deal-form" class="form-grid">
            <div class="form-field full"><label>Deal Title</label><input class="input" name="title" required placeholder="e.g. Annual Maintenance Contract — 12 Sites" /></div>
            <div class="form-field"><label>Company</label><input class="input" name="company_name" placeholder="Account / Business Name" /></div>
            <div class="form-field"><label>Contact Person</label><input class="input" name="contact_name" /></div>
            <div class="form-field"><label>Deal Value (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0" name="value" required /></div>
            <div class="form-field"><label>Stage</label><select class="select" name="stage"><option value="lead">Lead (15%)</option><option value="qualified">Qualified (35%)</option><option value="proposal">Proposal (60%)</option><option value="negotiation">Negotiation (80%)</option></select></div>
            <div class="form-field"><label>Expected Close Date</label><input class="input" type="date" name="expected_close_date" value="${ctx.addDaysIso(21)}" /></div>
            <div class="form-field"><label>Lead Source</label><input class="input" name="source" value="Inbound" /></div>
            <div class="form-field full"><label>Notes</label><input class="input" name="notes" /></div>
          </form>
        `,
        footerHtml: `<button class="btn btn-secondary" type="button" id="cd-c">Cancel</button><button class="btn btn-primary" type="submit" form="crm-deal-form">Create Deal</button>`,
        onMount: () => {
          document.getElementById('cd-c').onclick = ctx.closeModal;
          document.getElementById('crm-deal-form').onsubmit = async (e) => {
            e.preventDefault();
            const fd = new FormData(e.target);
            try {
              await ctx.api('/modules/crm_pipeline/deals', {
                method: 'POST',
                body: JSON.stringify({
                  title: fd.get('title'),
                  company_name: fd.get('company_name'),
                  contact_name: fd.get('contact_name'),
                  value_cents: ctx.parseMoneyToCents(fd.get('value')),
                  stage: fd.get('stage'),
                  expected_close_date: fd.get('expected_close_date'),
                  source: fd.get('source'),
                  notes: fd.get('notes'),
                }),
              });
              ctx.toast('Deal added to pipeline!', 'success');
              ctx.closeModal();
              renderCrmPipeline(root, ctx);
            } catch (err) { ctx.toast(err.message, 'error'); }
          };
        },
      });
    };

    document.getElementById('crm-new-deal')?.addEventListener('click', openNewDealModal);

    const body = document.getElementById('crm-body');
    const bindDealActions = () => {
      body.querySelectorAll('[data-mv-deal]').forEach((b) => {
        b.onclick = async () => {
          await ctx.api(`/modules/crm_pipeline/deals/${b.dataset.mvDeal}/stage`, {
            method: 'PUT',
            body: JSON.stringify({ stage: b.dataset.mvSt }),
          });
          renderCrmPipeline(root, ctx);
        };
      });
      body.querySelectorAll('[data-inv-deal]').forEach((b) => {
        b.onclick = async () => {
          try {
            const inv = await ctx.api(`/modules/crm_pipeline/deals/${b.dataset.invDeal}/convert-invoice`, { method: 'POST' });
            ctx.toast(`Deal marked Won & Invoice ${inv.invoice_number} created!`, 'success');
            ctx.state.dashboard = null;
            renderCrmPipeline(root, ctx);
          } catch (err) { ctx.toast(err.message, 'error'); }
        };
      });
      body.querySelectorAll('[data-pay-deal]').forEach((b) => {
        b.onclick = () => {
          const d = deals.find((x) => x.id === b.dataset.payDeal);
          if (!d) return;
          ctx.openModal({
            title: `Close & Collect · ${d.title}`,
            bodyHtml: `<div id="crm-pay-box"></div>`,
            footerHtml: `<button class="btn btn-secondary" id="cp-c">Cancel</button><button class="btn btn-success" id="cp-go">Mark Won &amp; Collect</button>`,
            onMount: () => {
              const box = document.getElementById('crm-pay-box');
              mountPaymentPicker(box, d.value_cents, ctx);
              document.getElementById('cp-c').onclick = ctx.closeModal;
              document.getElementById('cp-go').onclick = async () => {
                try {
                  await ctx.api(`/modules/crm_pipeline/deals/${d.id}/close-paid`, {
                    method: 'POST',
                    body: JSON.stringify({ payments: readPaymentPicker(box, ctx) }),
                  });
                  ctx.toast('Deal won and revenue collected!', 'success');
                  ctx.closeModal();
                  ctx.state.dashboard = null;
                  renderCrmPipeline(root, ctx);
                } catch (err) { ctx.toast(err.message, 'error'); }
              };
            },
          });
        };
      });
    };

    if (tab === 'pipeline') {
      const stages = [
        { id: 'lead', label: 'Lead' },
        { id: 'qualified', label: 'Qualified' },
        { id: 'proposal', label: 'Proposal' },
        { id: 'negotiation', label: 'Negotiation' },
        { id: 'won', label: 'Won' },
      ];
      body.innerHTML = `
        <div class="kanban kanban-5">
          ${stages.map((st, idx) => {
            const list = deals.filter((d) => d.stage === st.id);
            const sum = list.reduce((a, b) => a + b.value_cents, 0);
            const nextSt = stages[idx + 1]?.id;
            return `
              <div class="kanban-col">
                <div class="kanban-col-header"><span>${st.label} (${list.length})</span><span class="num" style="font-size:11.5px;color:var(--primary);">${ctx.esc(ctx.formatMoney(sum, true))}</span></div>
                ${list.length === 0 ? '<div style="font-size:12px;color:var(--text-soft);padding:10px 4px;">Empty</div>' : list.map((d) => `
                  <div class="card" style="padding:11px;margin-bottom:10px;">
                    <strong style="font-size:13px;">${ctx.esc(d.title)}</strong>
                    <div style="font-size:12px;color:var(--text-muted);margin-top:3px;">${ctx.esc(d.company_name || d.contact_name || 'Prospect')}</div>
                    <div class="num" style="font-weight:800;color:var(--primary);margin-top:6px;">${ctx.esc(ctx.formatMoney(d.value_cents))} <span style="font-weight:500;color:var(--text-soft);font-size:11px;">(${d.probability_pct}%)</span></div>
                    <div style="display:flex;gap:5px;flex-wrap:wrap;margin-top:8px;">
                      ${nextSt && st.id !== 'won' ? `<button class="btn btn-secondary btn-sm" data-mv-deal="${ctx.esc(d.id)}" data-mv-st="${nextSt}">Advance →</button>` : ''}
                      ${st.id !== 'won' && !d.invoice_id ? `<button class="btn btn-success btn-sm" data-inv-deal="${ctx.esc(d.id)}">Invoice</button>` : ''}
                      ${d.invoice_id ? '<span class="badge badge-emerald">Invoiced</span>' : ''}
                    </div>
                  </div>`).join('')}
              </div>
            `;
          }).join('')}
        </div>
      `;
      bindDealActions();
    } else if (tab === 'deals') {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Deal</th><th>Company / Contact</th><th>Stage</th><th class="text-right">Value</th><th class="text-right">Weighted</th><th class="text-right">Actions</th></tr></thead>
          <tbody>
            ${deals.length === 0 ? '<tr><td colspan="6"><div class="empty-state"><p>No sales deals yet.</p></div></td></tr>' : deals.map((d) => `
              <tr>
                <td><strong>${ctx.esc(d.title)}</strong><div class="num" style="font-size:12px;color:var(--text-muted);">${ctx.esc(d.deal_code)} · ${ctx.esc(d.source)}</div></td>
                <td><strong>${ctx.esc(d.company_name || '—')}</strong><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(d.contact_name)}</div></td>
                <td>${statusBadge(d.stage)} <span class="num" style="font-size:11.5px;color:var(--text-muted);">${d.probability_pct}%</span></td>
                <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(d.value_cents))}</td>
                <td class="text-right num">${ctx.esc(ctx.formatMoney(d.weighted_cents))}</td>
                <td class="text-right">
                  ${d.stage !== 'won' && d.stage !== 'lost' ? `<button class="btn btn-success btn-sm" data-pay-deal="${ctx.esc(d.id)}">Close &amp; Collect</button>` : ''}
                  ${!d.invoice_id && d.stage !== 'lost' ? `<button class="btn btn-secondary btn-sm" data-inv-deal="${ctx.esc(d.id)}">To Invoice</button>` : ''}
                  ${d.stage !== 'lost' && d.stage !== 'won' ? `<button class="btn btn-ghost btn-sm" data-mv-deal="${ctx.esc(d.id)}" data-mv-st="lost">Mark Lost</button>` : ''}
                </td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;
      bindDealActions();
    } else {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Done</th><th>Type</th><th>Deal</th><th>Follow-Up Summary</th><th>Due Date</th></tr></thead>
          <tbody>
            ${overview.activities.length === 0 ? '<tr><td colspan="5"><div class="empty-state"><p>No follow-up activities logged.</p></div></td></tr>' : overview.activities.map((a) => `
              <tr style="${a.completed ? 'opacity:0.6;' : ''}">
                <td><input type="checkbox" ${a.completed ? 'checked' : ''} data-tog-act="${ctx.esc(a.id)}" /></td>
                <td><span class="badge badge-sky">${ctx.esc(a.activity_type)}</span></td>
                <td><strong>${ctx.esc(a.deal_title)}</strong></td>
                <td style="${a.completed ? 'text-decoration:line-through;' : ''}">${ctx.esc(a.summary)}</td>
                <td class="num">${ctx.esc(a.due_date || '—')}</td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;

      document.getElementById('crm-new-act')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Log Sales Follow-Up',
          bodyHtml: `
            <form id="crm-act-form" class="form-grid">
              <div class="form-field full"><label>Deal</label><select class="select" name="deal_id" required>${deals.map((d) => `<option value="${ctx.esc(d.id)}">${ctx.esc(d.title)}</option>`).join('')}</select></div>
              <div class="form-field"><label>Activity Type</label><select class="select" name="activity_type"><option value="call">Phone Call</option><option value="meeting">Meeting</option><option value="demo">Product Demo</option><option value="email">Email</option><option value="note">Note</option></select></div>
              <div class="form-field"><label>Due Date</label><input class="input" type="date" name="due_date" value="${ctx.addDaysIso(2)}" /></div>
              <div class="form-field full"><label>Summary</label><input class="input" name="summary" required placeholder="e.g. Send revised commercial proposal" /></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="ca-c">Cancel</button><button class="btn btn-primary" type="submit" form="crm-act-form">Save Follow-Up</button>`,
          onMount: () => {
            document.getElementById('ca-c').onclick = ctx.closeModal;
            document.getElementById('crm-act-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api(`/modules/crm_pipeline/deals/${fd.get('deal_id')}/activities`, {
                  method: 'POST',
                  body: JSON.stringify({
                    activity_type: fd.get('activity_type'),
                    due_date: fd.get('due_date'),
                    summary: fd.get('summary'),
                  }),
                });
                ctx.toast('Follow-up logged.', 'success');
                ctx.closeModal();
                renderCrmPipeline(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });

      body.querySelectorAll('[data-tog-act]').forEach((cb) => {
        cb.onchange = async () => {
          await ctx.api(`/modules/crm_pipeline/activities/${cb.dataset.togAct}/toggle`, { method: 'POST' });
          renderCrmPipeline(root, ctx);
        };
      });
    }
  }

  // =========================================================================
  // 12. SUBSCRIPTIONS & MEMBERSHIPS (subscriptions)
  // =========================================================================

  async function renderSubscriptions(root, ctx) {
    const overview = await ctx.api('/modules/subscriptions/overview');
    const tab = getActiveTab('subscriptions');
    const k = overview.kpis;
    const plans = overview.plans || [];

    root.innerHTML = `
      <section class="kpi-grid">
        <div class="kpi-card"><span class="kpi-label">Monthly Recurring (MRR)</span><div class="kpi-value num" style="color:var(--emerald);">${ctx.esc(ctx.formatMoney(k.mrr_cents))}</div><span class="kpi-meta">${k.active_members} active subscriber(s)</span></div>
        <div class="kpi-card"><span class="kpi-label">Overdue Renewals</span><div class="kpi-value num" style="color:${k.overdue_members > 0 ? 'var(--rose)' : 'var(--emerald)'};">${k.overdue_members}</div><span class="kpi-meta">Past grace period</span></div>
        <div class="kpi-card"><span class="kpi-label">Total Collected</span><div class="kpi-value num">${ctx.esc(ctx.formatMoney(k.total_collected_cents))}</div><span class="kpi-meta">Across ${overview.payments.length} renewal(s)</span></div>
        <div class="kpi-card"><span class="kpi-label">Plans &amp; Paused</span><div class="kpi-value num">${k.total_plans}</div><span class="kpi-meta">${k.paused_or_cancelled} paused or cancelled</span></div>
      </section>

      <div class="toolbar">
        <div class="sub-tabs">
          <button data-subtab="members" class="${tab === 'members' ? 'active' : ''}">Subscribers (${overview.members.length})</button>
          <button data-subtab="plans" class="${tab === 'plans' ? 'active' : ''}">Plans (${plans.length})</button>
          <button data-subtab="payments" class="${tab === 'payments' ? 'active' : ''}">Renewal History (${overview.payments.length})</button>
        </div>
        <div>
          ${tab === 'plans' ? '<button class="btn btn-primary btn-sm" id="sub-new-plan">+ New Plan</button>' : `<button class="btn btn-primary btn-sm" id="sub-new-mem" ${plans.length === 0 ? 'disabled' : ''}>+ Enroll Subscriber</button>`}
        </div>
      </div>
      <div id="sub-body"></div>
    `;

    root.querySelectorAll('[data-subtab]').forEach((b) => {
      b.onclick = () => { setActiveTab('subscriptions', b.dataset.subtab); renderSubscriptions(root, ctx); };
    });

    const body = document.getElementById('sub-body');
    if (tab === 'members') {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Subscriber</th><th>Plan &amp; Cycle</th><th>Next Billing</th><th class="text-right">Rate</th><th class="text-right">Lifetime Paid</th><th class="text-right">Actions</th></tr></thead>
          <tbody>
            ${overview.members.length === 0 ? '<tr><td colspan="6"><div class="empty-state"><p>No subscribers yet. Create a membership plan and enroll your first member.</p></div></td></tr>' : overview.members.map((m) => `
              <tr>
                <td><strong>${ctx.esc(m.member_name)}</strong><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(m.member_code)} · ${ctx.esc(m.phone || m.email)}</div></td>
                <td><strong>${ctx.esc(m.plan_name)}</strong><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(m.billing_cycle)}</div></td>
                <td class="num">
                  <div><strong>${ctx.esc(m.next_billing_date)}</strong></div>
                  <div>${m.status !== 'active' ? statusBadge(m.status) : m.is_overdue ? '<span class="badge badge-rose">OVERDUE</span>' : m.in_grace ? '<span class="badge badge-amber">Grace Period</span>' : '<span class="badge badge-emerald">Current</span>'}</div>
                </td>
                <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(m.price_cents))}</td>
                <td class="text-right num">${ctx.esc(ctx.formatMoney(m.total_paid_cents))}</td>
                <td class="text-right">
                  ${m.status !== 'cancelled' ? `<button class="btn btn-success btn-sm" data-renew="${ctx.esc(m.id)}">Renew</button>` : ''}
                  ${m.status === 'active' ? `<button class="btn btn-ghost btn-sm" data-sub-st="${ctx.esc(m.id)}" data-st="paused">Pause</button>` : m.status === 'paused' ? `<button class="btn btn-secondary btn-sm" data-sub-st="${ctx.esc(m.id)}" data-st="active">Resume</button>` : ''}
                  ${m.status !== 'cancelled' ? `<button class="btn btn-danger btn-sm" data-sub-st="${ctx.esc(m.id)}" data-st="cancelled">Cancel</button>` : ''}
                </td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;

      document.getElementById('sub-new-mem')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Enroll New Subscriber',
          bodyHtml: `
            <form id="sub-mem-form" class="form-grid">
              <div class="form-field full"><label>Subscription Plan</label><select class="select" name="plan_id" id="sm-plan" required>${plans.map((p) => `<option value="${ctx.esc(p.id)}" data-price="${p.price_cents}">${ctx.esc(p.name)} — ${ctx.esc(ctx.formatMoney(p.price_cents))} / ${ctx.esc(p.billing_cycle)}</option>`).join('')}</select></div>
              <div class="form-field"><label>Member / Customer Name</label><input class="input" name="member_name" required /></div>
              <div class="form-field"><label>Phone</label><input class="input" name="phone" /></div>
              <div class="form-field"><label>Email</label><input class="input" name="email" /></div>
              <div class="form-field"><label>Start Date</label><input class="input" type="date" name="start_date" value="${ctx.todayIso()}" /></div>
              <div class="form-field full" id="sm-pay-box"></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="sm-c">Cancel</button><button class="btn btn-primary" type="submit" form="sub-mem-form">Enroll Subscriber</button>`,
          onMount: () => {
            document.getElementById('sm-c').onclick = ctx.closeModal;
            const box = document.getElementById('sm-pay-box');
            const sel = document.getElementById('sm-plan');
            const sync = () => {
              const pr = Number(sel.options[sel.selectedIndex]?.dataset.price || 0);
              mountPaymentPicker(box, pr, ctx, { allowPartial: true, initialCents: pr });
            };
            sync();
            sel.onchange = sync;
            document.getElementById('sub-mem-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api('/modules/subscriptions/members', {
                  method: 'POST',
                  body: JSON.stringify({
                    plan_id: fd.get('plan_id'),
                    member_name: fd.get('member_name'),
                    phone: fd.get('phone'),
                    email: fd.get('email'),
                    start_date: fd.get('start_date'),
                    payments: readPaymentPicker(box, ctx),
                  }),
                });
                ctx.toast('Subscriber enrolled!', 'success');
                ctx.closeModal();
                ctx.state.dashboard = null;
                renderSubscriptions(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });

      body.querySelectorAll('[data-renew]').forEach((b) => {
        b.onclick = () => {
          const m = overview.members.find((x) => x.id === b.dataset.renew);
          if (!m) return;
          ctx.openModal({
            title: `Renew Subscription · ${m.member_name}`,
            bodyHtml: `
              <div class="form-grid" style="margin-bottom:12px;">
                <div class="form-field"><label>Periods (${ctx.esc(m.billing_cycle)})</label><input class="input num" type="number" min="1" max="24" id="rn-per" value="1" /></div>
                <div class="form-field"><label>Payment Date</label><input class="input" type="date" id="rn-dt" value="${ctx.todayIso()}" /></div>
              </div>
              <div id="rn-pay-box"></div>
            `,
            footerHtml: `<button class="btn btn-secondary" id="rn-c">Cancel</button><button class="btn btn-success" id="rn-go">Collect Renewal</button>`,
            onMount: () => {
              const box = document.getElementById('rn-pay-box');
              const perEl = document.getElementById('rn-per');
              const sync = () => mountPaymentPicker(box, m.price_cents * Math.max(1, parseInt(perEl.value || '1', 10)), ctx);
              sync();
              perEl.oninput = sync;
              document.getElementById('rn-c').onclick = ctx.closeModal;
              document.getElementById('rn-go').onclick = async () => {
                try {
                  const res = await ctx.api(`/modules/subscriptions/members/${m.id}/renew`, {
                    method: 'POST',
                    body: JSON.stringify({
                      periods: Math.max(1, parseInt(perEl.value || '1', 10)),
                      paid_date: document.getElementById('rn-dt').value,
                      payments: readPaymentPicker(box, ctx),
                    }),
                  });
                  ctx.toast(`Renewed! Next billing: ${res.new_next_billing_date}`, 'success');
                  ctx.closeModal();
                  ctx.state.dashboard = null;
                  renderSubscriptions(root, ctx);
                } catch (err) { ctx.toast(err.message, 'error'); }
              };
            },
          });
        };
      });

      body.querySelectorAll('[data-sub-st]').forEach((b) => {
        b.onclick = async () => {
          await ctx.api(`/modules/subscriptions/members/${b.dataset.subSt}/status`, {
            method: 'PUT',
            body: JSON.stringify({ status: b.dataset.st }),
          });
          ctx.toast(`Subscription ${b.dataset.st}.`, 'success');
          renderSubscriptions(root, ctx);
        };
      });
    } else if (tab === 'plans') {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Plan Name</th><th>Cycle</th><th>Grace Days</th><th class="text-right">Price</th><th class="text-right">Active Members</th><th class="text-right">Actions</th></tr></thead>
          <tbody>
            ${plans.length === 0 ? '<tr><td colspan="6"><div class="empty-state"><p>No plans created yet.</p></div></td></tr>' : plans.map((p) => `
              <tr>
                <td><strong>${ctx.esc(p.name)}</strong><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(p.description)}</div></td>
                <td><span class="badge badge-sky">${ctx.esc(p.billing_cycle)}</span></td>
                <td class="num">${p.grace_days} days</td>
                <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(p.price_cents))}</td>
                <td class="text-right num">${p.member_count}</td>
                <td class="text-right"><button class="btn btn-danger btn-sm" data-del-plan="${ctx.esc(p.id)}">Delete</button></td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;

      document.getElementById('sub-new-plan')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Create Recurring Plan',
          bodyHtml: `
            <form id="sub-plan-form" class="form-grid">
              <div class="form-field full"><label>Plan Name</label><input class="input" name="name" required placeholder="e.g. Gold Gym Pass / Fiber 40Mbps" /></div>
              <div class="form-field"><label>Billing Cycle</label><select class="select" name="billing_cycle"><option value="weekly">Weekly</option><option value="monthly" selected>Monthly</option><option value="quarterly">Quarterly</option><option value="yearly">Yearly</option></select></div>
              <div class="form-field"><label>Price (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0" name="price" required /></div>
              <div class="form-field"><label>Grace Period (days)</label><input class="input num" type="number" min="0" max="60" name="grace_days" value="5" /></div>
              <div class="form-field"><label>Description</label><input class="input" name="description" /></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="sp-c">Cancel</button><button class="btn btn-primary" type="submit" form="sub-plan-form">Create Plan</button>`,
          onMount: () => {
            document.getElementById('sp-c').onclick = ctx.closeModal;
            document.getElementById('sub-plan-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api('/modules/subscriptions/plans', {
                  method: 'POST',
                  body: JSON.stringify({
                    name: fd.get('name'),
                    billing_cycle: fd.get('billing_cycle'),
                    price_cents: ctx.parseMoneyToCents(fd.get('price')),
                    grace_days: parseInt(fd.get('grace_days') || '5', 10),
                    description: fd.get('description'),
                  }),
                });
                ctx.toast('Subscription plan created!', 'success');
                ctx.closeModal();
                renderSubscriptions(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });

      body.querySelectorAll('[data-del-plan]').forEach((b) => {
        b.onclick = async () => {
          try {
            await ctx.api(`/modules/subscriptions/plans/${b.dataset.delPlan}`, { method: 'DELETE' });
            renderSubscriptions(root, ctx);
          } catch (err) { ctx.toast(err.message, 'error'); }
        };
      });
    } else {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Date</th><th>Subscriber</th><th>Plan</th><th>Channel</th><th>Extended Until</th><th class="text-right">Amount</th></tr></thead>
          <tbody>
            ${overview.payments.length === 0 ? '<tr><td colspan="6"><div class="empty-state"><p>No renewal payments recorded yet.</p></div></td></tr>' : overview.payments.map((p) => `
              <tr>
                <td class="num">${ctx.esc(p.paid_date)}</td>
                <td><strong>${ctx.esc(p.member_name)}</strong></td>
                <td>${ctx.esc(p.plan_name)} (x${p.periods_paid})</td>
                <td><span class="badge badge-muted">${ctx.esc(p.payment_summary)}</span></td>
                <td class="num">${ctx.esc(p.new_next_billing_date)}</td>
                <td class="text-right num" style="color:var(--emerald);font-weight:700;">${ctx.esc(ctx.formatMoney(p.amount_cents))}</td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;
    }
  }

  // =========================================================================
  // 13. ASSETS, FLEET & MAINTENANCE (assets)
  // =========================================================================

  async function renderAssets(root, ctx) {
    const overview = await ctx.api('/modules/assets/overview');
    const tab = getActiveTab('assets');
    const k = overview.kpis;
    const assets = overview.assets || [];

    root.innerHTML = `
      <section class="kpi-grid">
        <div class="kpi-card"><span class="kpi-label">Net Book Value</span><div class="kpi-value num">${ctx.esc(ctx.formatMoney(k.total_book_value_cents))}</div><span class="kpi-meta">Cost basis: ${ctx.esc(ctx.formatMoney(k.total_purchase_cents))}</span></div>
        <div class="kpi-card"><span class="kpi-label">Tracked Assets</span><div class="kpi-value num">${k.total_assets}</div><span class="kpi-meta">${k.in_maintenance} in maintenance · ${k.active_checkouts} checked out</span></div>
        <div class="kpi-card"><span class="kpi-label">Open Work Orders</span><div class="kpi-value num" style="color:${k.open_work_orders > 0 ? 'var(--amber)' : 'var(--emerald)'};">${k.open_work_orders}</div><span class="kpi-meta">Scheduled repairs &amp; servicing</span></div>
        <div class="kpi-card"><span class="kpi-label">Maintenance Spend</span><div class="kpi-value num">${ctx.esc(ctx.formatMoney(k.total_maintenance_spend_cents))}</div><span class="kpi-meta">Completed work orders booked</span></div>
      </section>

      <div class="toolbar">
        <div class="sub-tabs">
          <button data-astab="register" class="${tab === 'register' ? 'active' : ''}">Asset Register (${assets.length})</button>
          <button data-astab="maintenance" class="${tab === 'maintenance' ? 'active' : ''}">Maintenance &amp; Repairs (${overview.maintenance.length})</button>
          <button data-astab="checkouts" class="${tab === 'checkouts' ? 'active' : ''}">Custodian Checkouts (${overview.checkouts.length})</button>
        </div>
        <div>
          ${tab === 'maintenance' ? `<button class="btn btn-primary btn-sm" id="as-new-mnt" ${assets.length === 0 ? 'disabled' : ''}>+ Schedule Maintenance</button>` : '<button class="btn btn-primary btn-sm" id="as-new-asset">+ Register Asset</button>'}
        </div>
      </div>
      <div id="as-body"></div>
    `;

    root.querySelectorAll('[data-astab]').forEach((b) => {
      b.onclick = () => { setActiveTab('assets', b.dataset.astab); renderAssets(root, ctx); };
    });

    document.getElementById('as-new-asset')?.addEventListener('click', () => {
      ctx.openModal({
        title: 'Register Fixed Asset / Equipment',
        bodyHtml: `
          <form id="as-form" class="form-grid">
            <div class="form-field"><label>Asset Name</label><input class="input" name="name" required placeholder="e.g. Delivery Van KDA 210B" /></div>
            <div class="form-field"><label>Asset Tag (optional)</label><input class="input" name="asset_tag" placeholder="Auto-generated if blank" /></div>
            <div class="form-field"><label>Category</label><input class="input" name="category" value="Equipment" /></div>
            <div class="form-field"><label>Serial / Chassis No.</label><input class="input" name="serial_number" /></div>
            <div class="form-field"><label>Purchase Cost (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" name="purchase_cost" required /></div>
            <div class="form-field"><label>Salvage Value</label><input class="input num" type="number" step="0.01" name="salvage_value" value="0.00" /></div>
            <div class="form-field"><label>Useful Life (Years)</label><input class="input num" type="number" min="1" max="50" name="useful_life_years" value="5" /></div>
            <div class="form-field"><label>Purchase Date</label><input class="input" type="date" name="purchase_date" value="${ctx.todayIso()}" /></div>
            <div class="form-field"><label>Custodian / Dept</label><input class="input" name="custodian_name" /></div>
            <div class="form-field"><label>Next Service Date</label><input class="input" type="date" name="next_service_date" /></div>
          </form>
        `,
        footerHtml: `<button class="btn btn-secondary" type="button" id="as-c">Cancel</button><button class="btn btn-primary" type="submit" form="as-form">Register Asset</button>`,
        onMount: () => {
          document.getElementById('as-c').onclick = ctx.closeModal;
          document.getElementById('as-form').onsubmit = async (e) => {
            e.preventDefault();
            const fd = new FormData(e.target);
            try {
              await ctx.api('/modules/assets/assets', {
                method: 'POST',
                body: JSON.stringify({
                  name: fd.get('name'),
                  asset_tag: fd.get('asset_tag'),
                  category: fd.get('category'),
                  serial_number: fd.get('serial_number'),
                  purchase_cost_cents: ctx.parseMoneyToCents(fd.get('purchase_cost')),
                  salvage_value_cents: ctx.parseMoneyToCents(fd.get('salvage_value')),
                  useful_life_years: parseInt(fd.get('useful_life_years') || '5', 10),
                  purchase_date: fd.get('purchase_date'),
                  custodian_name: fd.get('custodian_name'),
                  next_service_date: fd.get('next_service_date'),
                }),
              });
              ctx.toast('Asset registered!', 'success');
              ctx.closeModal();
              renderAssets(root, ctx);
            } catch (err) { ctx.toast(err.message, 'error'); }
          };
        },
      });
    });

    const body = document.getElementById('as-body');
    if (tab === 'register') {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Asset</th><th>Custodian &amp; Location</th><th>Status / Service</th><th class="text-right">Cost</th><th class="text-right">Book Value</th><th class="text-right">Actions</th></tr></thead>
          <tbody>
            ${assets.length === 0 ? '<tr><td colspan="6"><div class="empty-state"><p>No fixed assets registered yet.</p></div></td></tr>' : assets.map((a) => `
              <tr>
                <td><strong>${ctx.esc(a.name)}</strong><div class="num" style="font-size:12px;color:var(--text-muted);">${ctx.esc(a.asset_tag)} · ${ctx.esc(a.category)} · Bought ${ctx.esc(a.purchase_date)}</div></td>
                <td><strong>${ctx.esc(a.custodian_name || 'Unassigned')}</strong><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(a.location || a.serial_number)}</div></td>
                <td>${statusBadge(a.status)} ${a.service_due ? '<span class="badge badge-rose">Service Due</span>' : a.next_service_date ? `<div class="num" style="font-size:11.5px;color:var(--text-muted);">Next: ${ctx.esc(a.next_service_date)}</div>` : ''}</td>
                <td class="text-right num">${ctx.esc(ctx.formatMoney(a.purchase_cost_cents))}</td>
                <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(a.current_book_value_cents))}<div style="font-size:11px;color:var(--text-soft);">-${ctx.esc(ctx.formatMoney(a.accumulated_depreciation_cents))} dep.</div></td>
                <td class="text-right">
                  <button class="btn btn-secondary btn-sm" data-co-asset="${ctx.esc(a.id)}">Assign</button>
                  <button class="btn btn-danger btn-sm" data-del-asset="${ctx.esc(a.id)}">Delete</button>
                </td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;

      body.querySelectorAll('[data-co-asset]').forEach((b) => {
        b.onclick = () => {
          const a = assets.find((x) => x.id === b.dataset.coAsset);
          if (!a) return;
          ctx.openModal({
            title: `Check Out / Assign · ${a.name}`,
            bodyHtml: `
              <form id="co-form" class="form-grid">
                <div class="form-field full"><label>Custodian / Staff Name</label><input class="input" name="custodian_name" required /></div>
                <div class="form-field"><label>Expected Return Date</label><input class="input" type="date" name="expected_return_date" /></div>
                <div class="form-field"><label>Condition Notes</label><input class="input" name="condition_notes" value="Good working condition" /></div>
              </form>
            `,
            footerHtml: `<button class="btn btn-secondary" type="button" id="co-c">Cancel</button><button class="btn btn-primary" type="submit" form="co-form">Check Out</button>`,
            onMount: () => {
              document.getElementById('co-c').onclick = ctx.closeModal;
              document.getElementById('co-form').onsubmit = async (e) => {
                e.preventDefault();
                const fd = new FormData(e.target);
                try {
                  await ctx.api(`/modules/assets/assets/${a.id}/checkout`, {
                    method: 'POST',
                    body: JSON.stringify(Object.fromEntries(fd.entries())),
                  });
                  ctx.toast('Asset assigned to custodian.', 'success');
                  ctx.closeModal();
                  renderAssets(root, ctx);
                } catch (err) { ctx.toast(err.message, 'error'); }
              };
            },
          });
        };
      });

      body.querySelectorAll('[data-del-asset]').forEach((b) => {
        b.onclick = async () => {
          if (!confirm('Delete this asset and its maintenance records?')) return;
          await ctx.api(`/modules/assets/assets/${b.dataset.delAsset}`, { method: 'DELETE' });
          renderAssets(root, ctx);
        };
      });
    } else if (tab === 'maintenance') {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Asset &amp; Work Order</th><th>Type</th><th>Scheduled</th><th>Status</th><th class="text-right">Cost</th><th class="text-right">Actions</th></tr></thead>
          <tbody>
            ${overview.maintenance.length === 0 ? '<tr><td colspan="6"><div class="empty-state"><p>No maintenance work orders scheduled.</p></div></td></tr>' : overview.maintenance.map((m) => `
              <tr>
                <td><strong>${ctx.esc(m.asset_name)} (${ctx.esc(m.asset_tag)})</strong><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(m.description)}${m.vendor_name ? ` · ${ctx.esc(m.vendor_name)}` : ''}</div></td>
                <td><span class="badge badge-sky">${ctx.esc(m.work_type)}</span></td>
                <td class="num">${ctx.esc(m.scheduled_date)}</td>
                <td>${statusBadge(m.status)}</td>
                <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(m.cost_cents))}</td>
                <td class="text-right">
                  ${m.status !== 'completed' ? `<button class="btn btn-success btn-sm" data-comp-mnt="${ctx.esc(m.id)}">Complete &amp; Book Cost</button>` : `<span class="num" style="font-size:12px;color:var(--text-soft);">${ctx.esc(m.completed_date || 'Done')}</span>`}
                </td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;

      document.getElementById('as-new-mnt')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Schedule Maintenance / Repair',
          bodyHtml: `
            <form id="mnt-form" class="form-grid">
              <div class="form-field full"><label>Asset</label><select class="select" name="asset_id" required>${assets.map((a) => `<option value="${ctx.esc(a.id)}">${ctx.esc(a.asset_tag)} — ${ctx.esc(a.name)}</option>`).join('')}</select></div>
              <div class="form-field"><label>Work Type</label><select class="select" name="work_type"><option value="preventive">Preventive Service</option><option value="repair">Breakdown Repair</option><option value="inspection">Inspection</option></select></div>
              <div class="form-field"><label>Scheduled Date</label><input class="input" type="date" name="scheduled_date" value="${ctx.todayIso()}" /></div>
              <div class="form-field full"><label>Description</label><input class="input" name="description" required placeholder="e.g. Replace alternator belt & oil change" /></div>
              <div class="form-field"><label>Vendor / Technician</label><input class="input" name="vendor_name" /></div>
              <div class="form-field"><label>Est. Cost (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" name="cost" value="0.00" /></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="mn-c">Cancel</button><button class="btn btn-primary" type="submit" form="mnt-form">Schedule</button>`,
          onMount: () => {
            document.getElementById('mn-c').onclick = ctx.closeModal;
            document.getElementById('mnt-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api('/modules/assets/maintenance', {
                  method: 'POST',
                  body: JSON.stringify({
                    asset_id: fd.get('asset_id'),
                    work_type: fd.get('work_type'),
                    scheduled_date: fd.get('scheduled_date'),
                    description: fd.get('description'),
                    vendor_name: fd.get('vendor_name'),
                    cost_cents: ctx.parseMoneyToCents(fd.get('cost')),
                  }),
                });
                ctx.toast('Maintenance work order created.', 'success');
                ctx.closeModal();
                renderAssets(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });

      body.querySelectorAll('[data-comp-mnt]').forEach((b) => {
        b.onclick = () => {
          const m = overview.maintenance.find((x) => x.id === b.dataset.compMnt);
          if (!m) return;
          ctx.openModal({
            title: `Complete Maintenance · ${m.asset_tag}`,
            bodyHtml: `
              <form id="cm-form" class="form-grid">
                <div class="form-field"><label>Final Cost (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" name="cost" value="${ctx.centsToInput(m.cost_cents)}" /></div>
                <div class="form-field"><label>Paid From Account</label><select class="select" name="account"><option value="Bank">Bank</option><option value="Mpesa">M-Pesa</option><option value="Cash">Cash</option></select></div>
                <div class="form-field full"><label>Next Preventive Service Date (optional)</label><input class="input" type="date" name="next_service_date" value="${ctx.addDaysIso(90)}" /></div>
              </form>
            `,
            footerHtml: `<button class="btn btn-secondary" type="button" id="cm-c">Cancel</button><button class="btn btn-success" type="submit" form="cm-form">Complete &amp; Post Expense</button>`,
            onMount: () => {
              document.getElementById('cm-c').onclick = ctx.closeModal;
              document.getElementById('cm-form').onsubmit = async (e) => {
                e.preventDefault();
                const fd = new FormData(e.target);
                try {
                  await ctx.api(`/modules/assets/maintenance/${m.id}/complete`, {
                    method: 'POST',
                    body: JSON.stringify({
                      cost_cents: ctx.parseMoneyToCents(fd.get('cost')),
                      account: fd.get('account'),
                      next_service_date: fd.get('next_service_date'),
                    }),
                  });
                  ctx.toast('Maintenance completed & cost booked!', 'success');
                  ctx.closeModal();
                  ctx.state.dashboard = null;
                  renderAssets(root, ctx);
                } catch (err) { ctx.toast(err.message, 'error'); }
              };
            },
          });
        };
      });
    } else {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Asset</th><th>Custodian</th><th>Checked Out</th><th>Expected Return</th><th>Status</th><th class="text-right">Action</th></tr></thead>
          <tbody>
            ${overview.checkouts.length === 0 ? '<tr><td colspan="6"><div class="empty-state"><p>No asset checkouts logged yet.</p></div></td></tr>' : overview.checkouts.map((c) => `
              <tr>
                <td><strong>${ctx.esc(c.asset_name)}</strong> <span class="num" style="font-size:12px;color:var(--text-muted);">(${ctx.esc(c.asset_tag)})</span></td>
                <td>${ctx.esc(c.custodian_name)}</td>
                <td class="num">${ctx.esc(c.checked_out_at.slice(0, 10))}</td>
                <td class="num">${ctx.esc(c.expected_return_date || '—')}</td>
                <td>${c.returned_at ? '<span class="badge badge-emerald">Returned</span>' : '<span class="badge badge-amber">Out</span>'}</td>
                <td class="text-right">${!c.returned_at ? `<button class="btn btn-secondary btn-sm" data-ret-co="${ctx.esc(c.id)}">Mark Returned</button>` : '—'}</td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;
      body.querySelectorAll('[data-ret-co]').forEach((b) => {
        b.onclick = async () => {
          await ctx.api(`/modules/assets/checkouts/${b.dataset.retCo}/return`, { method: 'POST' });
          ctx.toast('Asset checked back in.', 'success');
          renderAssets(root, ctx);
        };
      });
    }
  }

  // =========================================================================
  // 14. HELPDESK & SUPPORT TICKETS (helpdesk)
  // =========================================================================

  async function renderHelpdesk(root, ctx) {
    const overview = await ctx.api('/modules/helpdesk/overview');
    const tab = getActiveTab('helpdesk');
    const k = overview.kpis;
    const tickets = overview.tickets || [];

    root.innerHTML = `
      <section class="kpi-grid">
        <div class="kpi-card"><span class="kpi-label">Open Tickets</span><div class="kpi-value num">${k.open_tickets}</div><span class="kpi-meta">${k.urgent_high} high / urgent priority</span></div>
        <div class="kpi-card"><span class="kpi-label">SLA Breached</span><div class="kpi-value num" style="color:${k.sla_breached > 0 ? 'var(--rose)' : 'var(--emerald)'};">${k.sla_breached}</div><span class="kpi-meta">Past target response window</span></div>
        <div class="kpi-card"><span class="kpi-label">Resolved Tickets</span><div class="kpi-value num" style="color:var(--emerald);">${k.resolved_tickets}</div><span class="kpi-meta">Of ${k.total_tickets} total tickets</span></div>
        <div class="kpi-card"><span class="kpi-label">Billable Support</span><div class="kpi-value num">${ctx.esc(ctx.formatMoney(k.support_revenue_cents))}</div><span class="kpi-meta">Unpaid: ${ctx.esc(ctx.formatMoney(k.billable_unpaid_cents))}</span></div>
      </section>

      <div class="toolbar">
        <div class="sub-tabs">
          <button data-hdtab="inbox" class="${tab === 'inbox' ? 'active' : ''}">Ticket Inbox (${tickets.length})</button>
          <button data-hdtab="board" class="${tab === 'board' ? 'active' : ''}">SLA Board</button>
          <button data-hdtab="billable" class="${tab === 'billable' ? 'active' : ''}">Billable Support</button>
        </div>
        <button class="btn btn-primary btn-sm" id="hd-new-tkt">+ New Ticket</button>
      </div>
      <div id="hd-body"></div>
    `;

    root.querySelectorAll('[data-hdtab]').forEach((b) => {
      b.onclick = () => { setActiveTab('helpdesk', b.dataset.hdtab); renderHelpdesk(root, ctx); };
    });

    document.getElementById('hd-new-tkt').onclick = () => {
      ctx.openModal({
        title: 'Create Support Ticket',
        bodyHtml: `
          <form id="hd-tkt-form" class="form-grid">
            <div class="form-field full"><label>Subject</label><input class="input" name="subject" required placeholder="Brief summary of the issue" /></div>
            <div class="form-field"><label>Customer Name</label><input class="input" name="customer_name" required /></div>
            <div class="form-field"><label>Phone</label><input class="input" name="customer_phone" /></div>
            <div class="form-field"><label>Category</label><input class="input" name="category" value="General Support" /></div>
            <div class="form-field"><label>Priority (Sets SLA)</label><select class="select" name="priority"><option value="low">Low (72h)</option><option value="medium" selected>Medium (24h)</option><option value="high">High (12h)</option><option value="urgent">Urgent (4h)</option></select></div>
            <div class="form-field"><label>Assigned Staff</label><input class="input" name="assignee_name" value="${ctx.esc(ctx.state.user?.full_name || '')}" /></div>
            <div class="form-field"><label>Billable Fee (optional, ${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0" name="billable" value="0.00" /></div>
            <div class="form-field full"><label>Issue Description</label><textarea class="input" name="description" rows="3"></textarea></div>
          </form>
        `,
        footerHtml: `<button class="btn btn-secondary" type="button" id="hdt-c">Cancel</button><button class="btn btn-primary" type="submit" form="hd-tkt-form">Create Ticket</button>`,
        onMount: () => {
          document.getElementById('hdt-c').onclick = ctx.closeModal;
          document.getElementById('hd-tkt-form').onsubmit = async (e) => {
            e.preventDefault();
            const fd = new FormData(e.target);
            try {
              await ctx.api('/modules/helpdesk/tickets', {
                method: 'POST',
                body: JSON.stringify({
                  subject: fd.get('subject'),
                  customer_name: fd.get('customer_name'),
                  customer_phone: fd.get('customer_phone'),
                  category: fd.get('category'),
                  priority: fd.get('priority'),
                  assignee_name: fd.get('assignee_name'),
                  billable_cents: ctx.parseMoneyToCents(fd.get('billable')),
                  description: fd.get('description'),
                }),
              });
              ctx.toast('Support ticket created.', 'success');
              ctx.closeModal();
              renderHelpdesk(root, ctx);
            } catch (err) { ctx.toast(err.message, 'error'); }
          };
        },
      });
    };

    const openTicketModal = (t) => {
      const rem = Math.max(0, t.billable_cents - t.amount_paid_cents);
      ctx.openModal({
        title: `${t.ticket_code} · ${t.subject}`,
        bodyHtml: `
          <div style="margin-bottom:12px;font-size:13px;">
            <strong>${ctx.esc(t.customer_name)}</strong> ${t.customer_phone ? `· ${ctx.esc(t.customer_phone)}` : ''} · ${ctx.esc(t.category)}
            ${t.sla_breached ? '<span class="badge badge-rose" style="margin-left:6px;">SLA BREACHED</span>' : ''}
            ${t.description ? `<p style="margin:8px 0 0;color:var(--text-muted);">${ctx.esc(t.description)}</p>` : ''}
          </div>
          <div class="form-grid" style="margin-bottom:14px;">
            <div class="form-field"><label>Status</label><select class="select" id="tk-st">${['open', 'in_progress', 'waiting', 'resolved', 'closed'].map((s) => `<option value="${s}" ${t.status === s ? 'selected' : ''}>${s.replace('_', ' ')}</option>`).join('')}</select></div>
            <div class="form-field"><label>Priority</label><select class="select" id="tk-pr">${['low', 'medium', 'high', 'urgent'].map((p) => `<option value="${p}" ${t.priority === p ? 'selected' : ''}>${p}</option>`).join('')}</select></div>
            <div class="form-field"><label>Assignee</label><input class="input" id="tk-as" value="${ctx.esc(t.assignee_name)}" /></div>
            <div class="form-field"><label>Billable Fee (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" id="tk-bill" value="${ctx.centsToInput(t.billable_cents)}" /></div>
          </div>
          <div style="margin-bottom:14px;"><button class="btn btn-primary btn-sm" id="tk-save">Update Ticket</button> ${rem > 0 ? `<button class="btn btn-success btn-sm" id="tk-charge">Collect ${ctx.esc(ctx.formatMoney(rem))}</button>` : ''}</div>
          <div style="border-top:1px solid var(--border);padding-top:12px;">
            <strong style="font-size:13px;">Activity &amp; Notes (${t.comments.length})</strong>
            <div style="max-height:180px;overflow:auto;margin:8px 0;">
              ${t.comments.length === 0 ? '<div style="font-size:12px;color:var(--text-soft);">No notes yet.</div>' : t.comments.map((c) => `
                <div style="padding:8px 10px;border-radius:8px;background:var(--surface-hover);margin-bottom:6px;font-size:12.5px;">
                  <strong>${ctx.esc(c.author_name)}</strong> ${c.is_internal ? '<span class="badge badge-amber">Internal</span>' : '<span class="badge badge-sky">Reply</span>'}
                  <div style="margin-top:3px;">${ctx.esc(c.body)}</div>
                </div>`).join('')}
            </div>
            <form id="tk-cmt-form" style="display:flex;gap:8px;align-items:center;">
              <input class="input" name="body" required placeholder="Add update or internal note..." style="flex:1;" />
              <label style="font-size:12px;white-space:nowrap;"><input type="checkbox" name="is_internal" checked /> Internal</label>
              <button class="btn btn-secondary btn-sm" type="submit">Post</button>
            </form>
          </div>
        `,
        footerHtml: `<button class="btn btn-secondary" id="tk-close">Close</button>`,
        onMount: () => {
          document.getElementById('tk-close').onclick = ctx.closeModal;
          document.getElementById('tk-save').onclick = async () => {
            try {
              await ctx.api(`/modules/helpdesk/tickets/${t.id}`, {
                method: 'PUT',
                body: JSON.stringify({
                  status: document.getElementById('tk-st').value,
                  priority: document.getElementById('tk-pr').value,
                  assignee_name: document.getElementById('tk-as').value,
                  billable_cents: ctx.parseMoneyToCents(document.getElementById('tk-bill').value),
                }),
              });
              ctx.toast('Ticket updated.', 'success');
              ctx.closeModal();
              renderHelpdesk(root, ctx);
            } catch (err) { ctx.toast(err.message, 'error'); }
          };
          document.getElementById('tk-cmt-form').onsubmit = async (e) => {
            e.preventDefault();
            const fd = new FormData(e.target);
            await ctx.api(`/modules/helpdesk/tickets/${t.id}/comments`, {
              method: 'POST',
              body: JSON.stringify({ body: fd.get('body'), is_internal: fd.get('is_internal') === 'on' }),
            });
            ctx.toast('Note added.', 'success');
            ctx.closeModal();
            renderHelpdesk(root, ctx);
          };
          document.getElementById('tk-charge')?.addEventListener('click', () => {
            ctx.openModal({
              title: `Collect Support Fee · ${t.ticket_code}`,
              bodyHtml: `<div id="hd-chg-box"></div>`,
              footerHtml: `<button class="btn btn-secondary" id="hc-c">Cancel</button><button class="btn btn-success" id="hc-go">Collect Payment</button>`,
              onMount: () => {
                const box = document.getElementById('hd-chg-box');
                mountPaymentPicker(box, rem, ctx, { allowPartial: true, initialCents: rem });
                document.getElementById('hc-c').onclick = ctx.closeModal;
                document.getElementById('hc-go').onclick = async () => {
                  try {
                    await ctx.api(`/modules/helpdesk/tickets/${t.id}/charge`, {
                      method: 'POST',
                      body: JSON.stringify({ payments: readPaymentPicker(box, ctx) }),
                    });
                    ctx.toast('Support payment collected!', 'success');
                    ctx.closeModal();
                    ctx.state.dashboard = null;
                    renderHelpdesk(root, ctx);
                  } catch (err) { ctx.toast(err.message, 'error'); }
                };
              },
            });
          });
        },
      });
    };

    const body = document.getElementById('hd-body');
    if (tab === 'board') {
      const cols = ['open', 'in_progress', 'waiting', 'resolved'];
      body.innerHTML = `
        <div class="kanban kanban-4">
          ${cols.map((col) => {
            const list = tickets.filter((t) => t.status === col);
            return `
              <div class="kanban-col">
                <div class="kanban-col-header"><span>${col.replace('_', ' ')}</span><span class="badge badge-muted">${list.length}</span></div>
                ${list.map((t) => `
                  <div class="card" style="padding:11px;margin-bottom:9px;cursor:pointer;" data-open-tkt="${ctx.esc(t.id)}">
                    <div style="display:flex;justify-content:space-between;gap:6px;"><span class="num" style="font-size:11.5px;color:var(--text-muted);">${ctx.esc(t.ticket_code)}</span>${statusBadge(t.priority)}</div>
                    <strong style="font-size:13px;display:block;margin-top:4px;">${ctx.esc(t.subject)}</strong>
                    <div style="font-size:12px;color:var(--text-muted);margin-top:4px;">${ctx.esc(t.customer_name)} · ${ctx.esc(t.assignee_name)}</div>
                    ${t.sla_breached ? '<span class="badge badge-rose" style="margin-top:5px;">SLA Breached</span>' : ''}
                  </div>`).join('')}
              </div>
            `;
          }).join('')}
        </div>
      `;
    } else {
      const list = tab === 'billable' ? tickets.filter((t) => t.billable_cents > 0) : tickets;
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Ticket</th><th>Customer</th><th>Priority &amp; Status</th><th>Assignee</th><th class="text-right">Billable / Paid</th><th class="text-right">Action</th></tr></thead>
          <tbody>
            ${list.length === 0 ? '<tr><td colspan="6"><div class="empty-state"><p>No tickets in this view.</p></div></td></tr>' : list.map((t) => `
              <tr>
                <td><strong>${ctx.esc(t.subject)}</strong><div class="num" style="font-size:12px;color:var(--text-muted);">${ctx.esc(t.ticket_code)} · ${ctx.esc(t.category)} · ${t.comments.length} note(s)</div></td>
                <td><strong>${ctx.esc(t.customer_name)}</strong><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(t.customer_phone)}</div></td>
                <td>${statusBadge(t.priority)} ${statusBadge(t.status)} ${t.sla_breached ? '<span class="badge badge-rose">SLA!</span>' : ''}</td>
                <td>${ctx.esc(t.assignee_name || 'Unassigned')}</td>
                <td class="text-right num">${t.billable_cents > 0 ? `<strong>${ctx.esc(ctx.formatMoney(t.billable_cents))}</strong><div style="font-size:11.5px;color:var(--emerald);">Paid ${ctx.esc(ctx.formatMoney(t.amount_paid_cents))}</div>` : '—'}</td>
                <td class="text-right"><button class="btn btn-secondary btn-sm" data-open-tkt="${ctx.esc(t.id)}">Manage</button></td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;
    }

    body.querySelectorAll('[data-open-tkt]').forEach((el) => {
      el.onclick = () => {
        const t = tickets.find((x) => x.id === el.dataset.openTkt);
        if (t) openTicketModal(t);
      };
    });
  }

  // Register all 6 universal business modules into BizzyModules
  BM.registerModule({
    id: 'projects',
    name: 'Project Management',
    shortName: 'Projects',
    tagline: 'Projects, Kanban tasks, billable milestones, time logs, expenses & one-click invoicing',
    accent: 'linear-gradient(135deg, #4f46e5 0%, #2563eb 55%, #06b6d4 100%)',
    subNav: [
      { id: 'projects', label: 'Projects' },
      { id: 'kanban', label: 'Kanban Board' },
      { id: 'milestones', label: 'Milestones & Billing' },
      { id: 'time_exp', label: 'Time & Expenses' },
    ],
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="18" height="18" rx="2"/><path d="M9 3v18M15 3v12"/></svg>',
  }, 'projects', renderProjects);

  BM.registerModule({
    id: 'hr_payroll',
    name: 'HR & Payroll',
    shortName: 'HR & Payroll',
    tagline: 'Employees, leave approvals, salary advances, payroll runs, printable payslips & ledger payouts',
    accent: 'linear-gradient(135deg, #0f766e 0%, #10b981 55%, #34d399 100%)',
    subNav: [
      { id: 'payroll', label: 'Payroll & Payslips' },
      { id: 'employees', label: 'Employees' },
      { id: 'leave', label: 'Leave Requests' },
      { id: 'advances', label: 'Salary Advances' },
    ],
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M16 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2"/><circle cx="8.5" cy="7" r="4"/><path d="M20 8v6M23 11h-6"/></svg>',
  }, 'payroll', renderHrPayroll);

  BM.registerModule({
    id: 'crm_pipeline',
    name: 'Sales CRM & Pipeline',
    shortName: 'Sales CRM',
    tagline: 'Visual Kanban deals, weighted revenue forecast, follow-up tasks & invoice conversion',
    accent: 'linear-gradient(135deg, #7c3aed 0%, #6366f1 55%, #38bdf8 100%)',
    subNav: [
      { id: 'pipeline', label: 'Deal Pipeline' },
      { id: 'deals', label: 'All Deals' },
      { id: 'activities', label: 'Follow-Ups' },
    ],
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="22 3 2 3 10 12.46 10 19 14 21 14 12.46 22 3"/></svg>',
  }, 'pipeline', renderCrmPipeline);

  BM.registerModule({
    id: 'subscriptions',
    name: 'Subscriptions & Memberships',
    shortName: 'Subscriptions',
    tagline: 'Recurring plans, member renewals, grace/overdue status, pause/cancel & MRR tracking',
    accent: 'linear-gradient(135deg, #0284c7 0%, #0ea5e9 55%, #14b8a6 100%)',
    subNav: [
      { id: 'members', label: 'Subscribers' },
      { id: 'plans', label: 'Plans' },
      { id: 'payments', label: 'Renewal History' },
    ],
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="23 4 23 10 17 10"/><polyline points="1 20 1 14 7 14"/><path d="M3.51 9a9 9 0 0 1 14.85-3.36L23 10M1 14l4.64 4.36A9 9 0 0 0 20.49 15"/></svg>',
  }, 'members', renderSubscriptions);

  BM.registerModule({
    id: 'assets',
    name: 'Assets, Fleet & Maintenance',
    shortName: 'Assets & Fleet',
    tagline: 'Fixed asset register, straight-line depreciation, custodian checkouts & maintenance costing',
    accent: 'linear-gradient(135deg, #b45309 0%, #d97706 55%, #f59e0b 100%)',
    subNav: [
      { id: 'register', label: 'Asset Register' },
      { id: 'maintenance', label: 'Maintenance' },
      { id: 'checkouts', label: 'Checkouts' },
    ],
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 2L2 7l10 5 10-5-10-5z"/><path d="M2 17l10 5 10-5"/><path d="M2 12l10 5 10-5"/></svg>',
  }, 'register', renderAssets);

  BM.registerModule({
    id: 'helpdesk',
    name: 'Helpdesk & Support',
    shortName: 'Helpdesk',
    tagline: 'Customer ticket inbox, SLA priority timers, internal notes & billable repair charges',
    accent: 'linear-gradient(135deg, #be123c 0%, #e11d48 55%, #fb7185 100%)',
    subNav: [
      { id: 'inbox', label: 'Ticket Inbox' },
      { id: 'board', label: 'SLA Board' },
      { id: 'billable', label: 'Billable Support' },
    ],
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M3 18v-6a9 9 0 0 1 18 0v6"/><path d="M21 19a2 2 0 0 1-2 2h-1a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2h3zM3 19a2 2 0 0 0 2 2h1a2 2 0 0 0 2-2v-3a2 2 0 0 0-2-2H3z"/></svg>',
  }, 'inbox', renderHelpdesk);
})();
