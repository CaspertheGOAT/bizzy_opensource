(() => {
  'use strict';

  const BM = window.BizzyModules;
  if (!BM || !BM.registerModule) return;

  const { mountPaymentPicker, readPaymentPicker, getActiveTab, setActiveTab } = BM;

  function badge(s) {
    const map = {
      completed: 'badge-emerald',
      paid: 'badge-emerald',
      delivered: 'badge-emerald',
      present: 'badge-emerald',
      active: 'badge-emerald',
      on_sale: 'badge-emerald',
      live: 'badge-primary',
      ready: 'badge-sky',
      in_bay: 'badge-sky',
      dispensing: 'badge-sky',
      in_consultation: 'badge-sky',
      enrolled: 'badge-sky',
      checked_in: 'badge-primary',
      diagnosing: 'badge-amber',
      waiting: 'badge-amber',
      partial: 'badge-amber',
      late: 'badge-amber',
      draft: 'badge-amber',
      unpaid: 'badge-rose',
      absent: 'badge-rose',
      cancelled: 'badge-muted',
      dropped: 'badge-muted',
      archived: 'badge-muted',
    };
    return `<span class="badge ${map[s] || 'badge-muted'}">${String(s || '').replace(/_/g, ' ')}</span>`;
  }

  // =========================================================================
  // 15. CLINIC & PHARMACY (clinic)
  // =========================================================================

  async function renderClinic(root, ctx) {
    const overview = await ctx.api('/modules/clinic/overview');
    const tab = getActiveTab('clinic');
    const k = overview.kpis;
    const patients = overview.patients || [];
    const batches = overview.batches || [];
    const usableBatches = batches.filter((b) => !b.is_expired && b.qty_remaining > 0);

    root.innerHTML = `
      <section class="kpi-grid">
        <div class="kpi-card"><span class="kpi-label">Patients &amp; Active Visits</span><div class="kpi-value num">${k.active_visits}</div><span class="kpi-meta">${k.visits_today} today · ${k.total_patients} registered</span></div>
        <div class="kpi-card"><span class="kpi-label">Expiring / Expired Stock</span><div class="kpi-value num" style="color:${k.expiring_batches > 0 ? 'var(--rose)' : 'var(--emerald)'};">${k.expiring_batches}</div><span class="kpi-meta">Batches expiring within 60 days</span></div>
        <div class="kpi-card"><span class="kpi-label">Unpaid Visit Balances</span><div class="kpi-value num" style="color:${k.unpaid_balance_cents > 0 ? 'var(--amber)' : 'var(--emerald)'};">${ctx.esc(ctx.formatMoney(k.unpaid_balance_cents))}</div><span class="kpi-meta">Co-pays &amp; pending bills</span></div>
        <div class="kpi-card"><span class="kpi-label">Clinic &amp; Pharmacy Revenue</span><div class="kpi-value num" style="color:var(--emerald);">${ctx.esc(ctx.formatMoney(k.revenue_collected_cents))}</div><span class="kpi-meta">Collected across visits</span></div>
      </section>

      <div class="toolbar">
        <div class="sub-tabs">
          <button data-cltab="visits" class="${tab === 'visits' ? 'active' : ''}">Visits &amp; Billing (${overview.visits.length})</button>
          <button data-cltab="patients" class="${tab === 'patients' ? 'active' : ''}">Patients (${patients.length})</button>
          <button data-cltab="pharmacy" class="${tab === 'pharmacy' ? 'active' : ''}">Pharmacy Batches (${batches.length})</button>
        </div>
        <div>
          ${tab === 'visits' ? `<button class="btn btn-primary btn-sm" id="cl-new-visit" ${patients.length === 0 ? 'disabled' : ''}>+ New Patient Visit</button>` : ''}
          ${tab === 'patients' ? '<button class="btn btn-primary btn-sm" id="cl-new-pt">+ Register Patient</button>' : ''}
          ${tab === 'pharmacy' ? '<button class="btn btn-primary btn-sm" id="cl-new-batch">+ Receive Medicine Batch</button>' : ''}
        </div>
      </div>
      <div id="cl-body"></div>
    `;

    root.querySelectorAll('[data-cltab]').forEach((b) => {
      b.onclick = () => { setActiveTab('clinic', b.dataset.cltab); renderClinic(root, ctx); };
    });

    const body = document.getElementById('cl-body');
    if (tab === 'visits') {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Visit &amp; Patient</th><th>Clinical Notes &amp; Rx</th><th>Status</th><th class="text-right">Total</th><th class="text-right">Balance</th><th class="text-right">Actions</th></tr></thead>
          <tbody>
            ${overview.visits.length === 0 ? '<tr><td colspan="6"><div class="empty-state"><p>No clinical visits logged yet.</p></div></td></tr>' : overview.visits.map((v) => `
              <tr>
                <td><strong>${ctx.esc(v.patient_name)}</strong><div class="num" style="font-size:12px;color:var(--text-muted);">${ctx.esc(v.visit_code)} · ${ctx.esc(v.visit_date)} · ${ctx.esc(v.doctor_name)}</div></td>
                <td style="max-width:280px;">
                  <div style="font-size:12.5px;"><strong>Dx:</strong> ${ctx.esc(v.diagnosis || v.chief_complaint || 'Consultation')}</div>
                  ${v.items.length > 0 ? `<div style="font-size:11.5px;color:var(--text-muted);">Dispensed: ${v.items.map((i) => `${ctx.esc(i.product_name)} x${i.quantity}`).join(', ')}</div>` : ''}
                </td>
                <td>${badge(v.status)} ${badge(v.payment_status)}</td>
                <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(v.total_cents))}${v.insurance_covered_cents > 0 ? `<div style="font-size:11px;color:var(--sky);">Ins: ${ctx.esc(ctx.formatMoney(v.insurance_covered_cents))}</div>` : ''}</td>
                <td class="text-right num" style="font-weight:700;color:${v.balance_cents > 0 ? 'var(--rose)' : 'var(--emerald)'};">${ctx.esc(ctx.formatMoney(v.balance_cents))}</td>
                <td class="text-right">
                  ${usableBatches.length > 0 ? `<button class="btn btn-secondary btn-sm" data-disp="${ctx.esc(v.id)}">Dispense</button>` : ''}
                  ${v.balance_cents > 0 ? `<button class="btn btn-success btn-sm" data-pay-v="${ctx.esc(v.id)}">Bill / Co-Pay</button>` : '<span style="font-size:12px;color:var(--text-soft);">Paid</span>'}
                </td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;

      document.getElementById('cl-new-visit')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Register Clinical Visit',
          bodyHtml: `
            <form id="cl-v-form" class="form-grid">
              <div class="form-field full"><label>Patient</label><select class="select" name="patient_id" required>${patients.map((p) => `<option value="${ctx.esc(p.id)}">${ctx.esc(p.patient_code)} — ${ctx.esc(p.full_name)}${p.allergies ? ` (Allergy: ${ctx.esc(p.allergies)})` : ''}</option>`).join('')}</select></div>
              <div class="form-field"><label>Attending Clinician / Doctor</label><input class="input" name="doctor_name" value="${ctx.esc(ctx.state.user?.full_name || '')}" /></div>
              <div class="form-field"><label>Consultation Fee (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0" name="consultation_fee" value="2000.00" /></div>
              <div class="form-field full"><label>Chief Complaint</label><input class="input" name="chief_complaint" placeholder="Symptoms / reason for visit" /></div>
              <div class="form-field full"><label>Diagnosis</label><input class="input" name="diagnosis" /></div>
              <div class="form-field full"><label>Prescription Notes</label><input class="input" name="prescription_notes" /></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="clv-c">Cancel</button><button class="btn btn-primary" type="submit" form="cl-v-form">Start Visit</button>`,
          onMount: () => {
            document.getElementById('clv-c').onclick = ctx.closeModal;
            document.getElementById('cl-v-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api('/modules/clinic/visits', {
                  method: 'POST',
                  body: JSON.stringify({
                    patient_id: fd.get('patient_id'),
                    doctor_name: fd.get('doctor_name'),
                    consultation_fee_cents: ctx.parseMoneyToCents(fd.get('consultation_fee')),
                    chief_complaint: fd.get('chief_complaint'),
                    diagnosis: fd.get('diagnosis'),
                    prescription_notes: fd.get('prescription_notes'),
                  }),
                });
                ctx.toast('Patient visit opened.', 'success');
                ctx.closeModal();
                renderClinic(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });

      body.querySelectorAll('[data-disp]').forEach((b) => {
        b.onclick = () => {
          const v = overview.visits.find((x) => x.id === b.dataset.disp);
          if (!v) return;
          ctx.openModal({
            title: `Dispense Medicine · ${v.patient_name}`,
            bodyHtml: `
              <form id="cl-disp-form" class="form-grid">
                <div class="form-field full"><label>Select Non-Expired Batch</label><select class="select" name="batch_id" required>${usableBatches.map((bt) => `<option value="${ctx.esc(bt.id)}">${ctx.esc(bt.product_name)} [${ctx.esc(bt.batch_no)}] · Exp ${ctx.esc(bt.expiry_date)} · Qty ${bt.qty_remaining} · ${ctx.esc(ctx.formatMoney(bt.unit_price_cents))}</option>`).join('')}</select></div>
                <div class="form-field full"><label>Quantity to Dispense</label><input class="input num" type="number" min="1" name="quantity" value="1" required /></div>
              </form>
            `,
            footerHtml: `<button class="btn btn-secondary" type="button" id="cld-c">Cancel</button><button class="btn btn-primary" type="submit" form="cl-disp-form">Dispense &amp; Add to Bill</button>`,
            onMount: () => {
              document.getElementById('cld-c').onclick = ctx.closeModal;
              document.getElementById('cl-disp-form').onsubmit = async (e) => {
                e.preventDefault();
                const fd = new FormData(e.target);
                try {
                  await ctx.api(`/modules/clinic/visits/${v.id}/dispense`, {
                    method: 'POST',
                    body: JSON.stringify({
                      batch_id: fd.get('batch_id'),
                      quantity: parseInt(fd.get('quantity') || '1', 10),
                    }),
                  });
                  ctx.toast('Medicine dispensed and stock deducted!', 'success');
                  ctx.closeModal();
                  renderClinic(root, ctx);
                } catch (err) { ctx.toast(err.message, 'error'); }
              };
            },
          });
        };
      });

      body.querySelectorAll('[data-pay-v]').forEach((b) => {
        b.onclick = () => {
          const v = overview.visits.find((x) => x.id === b.dataset.payV);
          if (!v) return;
          ctx.openModal({
            title: `Settle Visit · ${v.visit_code} (${v.patient_name})`,
            bodyHtml: `
              <div class="form-grid" style="margin-bottom:12px;">
                <div class="form-field full"><label>Insurance Covered Amount (optional, ${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0" id="cl-ins-cov" value="0.00" /></div>
              </div>
              <div id="cl-pay-box"></div>
            `,
            footerHtml: `<button class="btn btn-secondary" id="clp-c">Cancel</button><button class="btn btn-success" id="clp-go">Settle &amp; Complete</button>`,
            onMount: () => {
              const box = document.getElementById('cl-pay-box');
              const insEl = document.getElementById('cl-ins-cov');
              const sync = () => {
                const copay = Math.max(0, v.balance_cents - ctx.parseMoneyToCents(insEl.value));
                mountPaymentPicker(box, copay, ctx, { allowPartial: true, initialCents: copay });
              };
              sync();
              insEl.oninput = sync;
              document.getElementById('clp-c').onclick = ctx.closeModal;
              document.getElementById('clp-go').onclick = async () => {
                try {
                  await ctx.api(`/modules/clinic/visits/${v.id}/pay`, {
                    method: 'POST',
                    body: JSON.stringify({
                      insurance_covered_cents: ctx.parseMoneyToCents(insEl.value),
                      payments: readPaymentPicker(box, ctx),
                      mark_completed: true,
                    }),
                  });
                  ctx.toast('Visit payment settled!', 'success');
                  ctx.closeModal();
                  ctx.state.dashboard = null;
                  renderClinic(root, ctx);
                } catch (err) { ctx.toast(err.message, 'error'); }
              };
            },
          });
        };
      });
    } else if (tab === 'patients') {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Patient</th><th>Demographics</th><th>Allergies</th><th>Insurance</th><th class="text-right">Action</th></tr></thead>
          <tbody>
            ${patients.length === 0 ? '<tr><td colspan="5"><div class="empty-state"><p>No patients registered yet.</p></div></td></tr>' : patients.map((p) => `
              <tr>
                <td><strong>${ctx.esc(p.full_name)}</strong><div class="num" style="font-size:12px;color:var(--text-muted);">${ctx.esc(p.patient_code)} · ${ctx.esc(p.phone)}</div></td>
                <td>${ctx.esc(p.gender || '—')} · ${ctx.esc(p.blood_group || '—')}<div class="num" style="font-size:12px;color:var(--text-muted);">DOB: ${ctx.esc(p.date_of_birth || '—')}</div></td>
                <td>${p.allergies ? `<span class="badge badge-rose">${ctx.esc(p.allergies)}</span>` : '<span style="color:var(--text-soft);">None</span>'}</td>
                <td>${p.insurance_provider ? `<strong>${ctx.esc(p.insurance_provider)}</strong><div class="num" style="font-size:12px;color:var(--text-muted);">${ctx.esc(p.insurance_number)}</div>` : 'Self-pay'}</td>
                <td class="text-right"><button class="btn btn-danger btn-sm" data-del-pt="${ctx.esc(p.id)}">Delete</button></td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;

      document.getElementById('cl-new-pt')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Register Patient',
          bodyHtml: `
            <form id="cl-pt-form" class="form-grid">
              <div class="form-field"><label>Full Name</label><input class="input" name="full_name" required /></div>
              <div class="form-field"><label>Phone</label><input class="input" name="phone" /></div>
              <div class="form-field"><label>Date of Birth</label><input class="input" type="date" name="date_of_birth" /></div>
              <div class="form-field"><label>Gender</label><select class="select" name="gender"><option value="Female">Female</option><option value="Male">Male</option><option value="Other">Other</option></select></div>
              <div class="form-field"><label>Blood Group</label><input class="input" name="blood_group" placeholder="e.g. O+" /></div>
              <div class="form-field"><label>Known Allergies</label><input class="input" name="allergies" placeholder="e.g. Penicillin, Sulfa" /></div>
              <div class="form-field"><label>Insurance Provider</label><input class="input" name="insurance_provider" /></div>
              <div class="form-field"><label>Member / Policy No.</label><input class="input" name="insurance_number" /></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="cpt-c">Cancel</button><button class="btn btn-primary" type="submit" form="cl-pt-form">Register Patient</button>`,
          onMount: () => {
            document.getElementById('cpt-c').onclick = ctx.closeModal;
            document.getElementById('cl-pt-form').onsubmit = async (e) => {
              e.preventDefault();
              try {
                await ctx.api('/modules/clinic/patients', {
                  method: 'POST',
                  body: JSON.stringify(Object.fromEntries(new FormData(e.target).entries())),
                });
                ctx.toast('Patient registered!', 'success');
                ctx.closeModal();
                renderClinic(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });

      body.querySelectorAll('[data-del-pt]').forEach((b) => {
        b.onclick = async () => {
          try {
            await ctx.api(`/modules/clinic/patients/${b.dataset.delPt}`, { method: 'DELETE' });
            renderClinic(root, ctx);
          } catch (err) { ctx.toast(err.message, 'error'); }
        };
      });
    } else {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Medicine &amp; Batch</th><th>Expiry Date</th><th class="text-right">Stock Qty</th><th class="text-right">Unit Price</th><th>Status</th></tr></thead>
          <tbody>
            ${batches.length === 0 ? '<tr><td colspan="5"><div class="empty-state"><p>No pharmacy batches stocked yet.</p></div></td></tr>' : batches.map((b) => `
              <tr>
                <td><strong>${ctx.esc(b.product_name)}</strong><div class="num" style="font-size:12px;color:var(--text-muted);">Batch ${ctx.esc(b.batch_no)}</div></td>
                <td class="num">${ctx.esc(b.expiry_date)}</td>
                <td class="text-right num" style="font-weight:700;">${b.qty_remaining}</td>
                <td class="text-right num">${ctx.esc(ctx.formatMoney(b.unit_price_cents))}</td>
                <td>${b.is_expired ? '<span class="badge badge-rose">EXPIRED (Blocked)</span>' : b.expiring_soon ? '<span class="badge badge-amber">Expiring Soon</span>' : '<span class="badge badge-emerald">Good</span>'}</td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;

      document.getElementById('cl-new-batch')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Receive Pharmacy Stock Batch',
          bodyHtml: `
            <form id="cl-bt-form" class="form-grid">
              <div class="form-field full"><label>Medicine / Supply Name</label><input class="input" name="product_name" required placeholder="e.g. Azithromycin 500mg (Pack of 3)" /></div>
              <div class="form-field"><label>Batch Number</label><input class="input" name="batch_no" required placeholder="e.g. AZI-2604" /></div>
              <div class="form-field"><label>Expiry Date</label><input class="input" type="date" name="expiry_date" value="${ctx.addDaysIso(365)}" required /></div>
              <div class="form-field"><label>Quantity</label><input class="input num" type="number" min="1" name="qty_remaining" value="25" required /></div>
              <div class="form-field"><label>Dispense Unit Price (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0" name="unit_price" required /></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="cbt-c">Cancel</button><button class="btn btn-primary" type="submit" form="cl-bt-form">Add Batch</button>`,
          onMount: () => {
            document.getElementById('cbt-c').onclick = ctx.closeModal;
            document.getElementById('cl-bt-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api('/modules/clinic/batches', {
                  method: 'POST',
                  body: JSON.stringify({
                    product_name: fd.get('product_name'),
                    batch_no: fd.get('batch_no'),
                    expiry_date: fd.get('expiry_date'),
                    qty_remaining: parseInt(fd.get('qty_remaining') || '1', 10),
                    unit_price_cents: ctx.parseMoneyToCents(fd.get('unit_price')),
                  }),
                });
                ctx.toast('Pharmacy batch received!', 'success');
                ctx.closeModal();
                renderClinic(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });
    }
  }

  // =========================================================================
  // 16. AUTO GARAGE & WORKSHOP (workshop)
  // =========================================================================

  async function renderWorkshop(root, ctx) {
    const [overview, products] = await Promise.all([
      ctx.api('/modules/workshop/overview'),
      ctx.api('/products?kind=product').catch(() => []),
    ]);
    const tab = getActiveTab('workshop');
    const k = overview.kpis;
    const vehicles = overview.vehicles || [];
    const jobs = overview.jobs || [];

    root.innerHTML = `
      <section class="kpi-grid">
        <div class="kpi-card"><span class="kpi-label">Active Job Cards</span><div class="kpi-value num">${k.active_jobs}</div><span class="kpi-meta">${k.ready_for_pickup} ready for pickup</span></div>
        <div class="kpi-card"><span class="kpi-label">Registered Vehicles</span><div class="kpi-value num">${k.total_vehicles}</div><span class="kpi-meta">Complete service history</span></div>
        <div class="kpi-card"><span class="kpi-label">Unpaid Job Balances</span><div class="kpi-value num" style="color:${k.unpaid_balance_cents > 0 ? 'var(--amber)' : 'var(--emerald)'};">${ctx.esc(ctx.formatMoney(k.unpaid_balance_cents))}</div><span class="kpi-meta">Pending collection</span></div>
        <div class="kpi-card"><span class="kpi-label">Workshop Revenue</span><div class="kpi-value num" style="color:var(--emerald);">${ctx.esc(ctx.formatMoney(k.total_revenue_cents))}</div><span class="kpi-meta">Parts + mechanic labor paid</span></div>
      </section>

      <div class="toolbar">
        <div class="sub-tabs">
          <button data-wstab="jobs" class="${tab === 'jobs' ? 'active' : ''}">Job Cards (${jobs.length})</button>
          <button data-wstab="vehicles" class="${tab === 'vehicles' ? 'active' : ''}">Vehicles (${vehicles.length})</button>
        </div>
        <div>
          ${tab === 'jobs' ? `<button class="btn btn-primary btn-sm" id="ws-new-job" ${vehicles.length === 0 ? 'disabled' : ''}>+ Open Job Card</button>` : '<button class="btn btn-primary btn-sm" id="ws-new-veh">+ Register Vehicle</button>'}
        </div>
      </div>
      <div id="ws-body"></div>
    `;

    root.querySelectorAll('[data-wstab]').forEach((b) => {
      b.onclick = () => { setActiveTab('workshop', b.dataset.wstab); renderWorkshop(root, ctx); };
    });

    const body = document.getElementById('ws-body');
    if (tab === 'jobs') {
      const stages = ['checked_in', 'diagnosing', 'in_bay', 'ready', 'delivered'];
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Job &amp; Vehicle</th><th>Complaint &amp; Mechanic</th><th>Stage</th><th class="text-right">Parts / Labor</th><th class="text-right">Balance</th><th class="text-right">Actions</th></tr></thead>
          <tbody>
            ${jobs.length === 0 ? '<tr><td colspan="6"><div class="empty-state"><p>No job cards yet. Register a vehicle and open a job card.</p></div></td></tr>' : jobs.map((j) => {
              const nextSt = stages[stages.indexOf(j.status) + 1];
              return `
              <tr>
                <td><strong>${ctx.esc(j.plate_number)} · ${ctx.esc(j.vehicle_label)}</strong><div class="num" style="font-size:12px;color:var(--text-muted);">${ctx.esc(j.job_code)} · ${ctx.esc(j.owner_name)} (${j.mileage_in.toLocaleString()} km)</div></td>
                <td style="max-width:260px;"><div>${ctx.esc(j.complaint)}</div><div style="font-size:12px;color:var(--text-muted);">Mechanic: ${ctx.esc(j.mechanic_name)} · ${j.lines.length} line(s)</div></td>
                <td>${badge(j.status)} ${badge(j.payment_status)}</td>
                <td class="text-right num"><strong>${ctx.esc(ctx.formatMoney(j.total_cents))}</strong><div style="font-size:11.5px;color:var(--text-muted);">P: ${ctx.esc(ctx.formatMoney(j.parts_cents))} · L: ${ctx.esc(ctx.formatMoney(j.labor_cents))}</div></td>
                <td class="text-right num" style="font-weight:700;color:${j.balance_cents > 0 ? 'var(--rose)' : 'var(--emerald)'};">${ctx.esc(ctx.formatMoney(j.balance_cents))}</td>
                <td class="text-right">
                  ${j.status !== 'delivered' ? `<button class="btn btn-secondary btn-sm" data-add-line="${ctx.esc(j.id)}">+ Part/Labor</button>` : ''}
                  ${nextSt && nextSt !== 'delivered' ? `<button class="btn btn-ghost btn-sm" data-adv-job="${ctx.esc(j.id)}" data-st="${nextSt}">→ ${nextSt.replace('_', ' ')}</button>` : ''}
                  ${j.balance_cents > 0 ? `<button class="btn btn-success btn-sm" data-pay-job="${ctx.esc(j.id)}">Pay &amp; Deliver</button>` : j.status !== 'delivered' ? `<button class="btn btn-primary btn-sm" data-adv-job="${ctx.esc(j.id)}" data-st="delivered">Deliver</button>` : 'Done'}
                </td>
              </tr>`;
            }).join('')}
          </tbody>
        </table></div></div>
      `;

      document.getElementById('ws-new-job')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Check In Vehicle — New Job Card',
          bodyHtml: `
            <form id="ws-job-form" class="form-grid">
              <div class="form-field full"><label>Vehicle</label><select class="select" name="vehicle_id" required>${vehicles.map((v) => `<option value="${ctx.esc(v.id)}">${ctx.esc(v.plate_number)} — ${v.year} ${ctx.esc(v.make)} ${ctx.esc(v.model)} (${ctx.esc(v.owner_name)})</option>`).join('')}</select></div>
              <div class="form-field"><label>Assigned Mechanic</label><input class="input" name="mechanic_name" value="${ctx.esc(ctx.state.user?.full_name || '')}" /></div>
              <div class="form-field"><label>Odometer (km)</label><input class="input num" type="number" min="0" name="mileage_in" value="0" /></div>
              <div class="form-field full"><label>Customer Complaint / Work Requested</label><input class="input" name="complaint" required placeholder="e.g. Engine misfire & 60k service" /></div>
              <div class="form-field full"><label>Initial Inspection / Labor Fee (optional, ${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0" name="initial_labor" value="0.00" /></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="wsj-c">Cancel</button><button class="btn btn-primary" type="submit" form="ws-job-form">Open Job Card</button>`,
          onMount: () => {
            document.getElementById('wsj-c').onclick = ctx.closeModal;
            document.getElementById('ws-job-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api('/modules/workshop/jobs', {
                  method: 'POST',
                  body: JSON.stringify({
                    vehicle_id: fd.get('vehicle_id'),
                    mechanic_name: fd.get('mechanic_name'),
                    mileage_in: parseInt(fd.get('mileage_in') || '0', 10),
                    complaint: fd.get('complaint'),
                    initial_labor_cents: ctx.parseMoneyToCents(fd.get('initial_labor')),
                  }),
                });
                ctx.toast('Job card opened!', 'success');
                ctx.closeModal();
                renderWorkshop(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });

      body.querySelectorAll('[data-adv-job]').forEach((b) => {
        b.onclick = async () => {
          await ctx.api(`/modules/workshop/jobs/${b.dataset.advJob}/status`, {
            method: 'PUT',
            body: JSON.stringify({ status: b.dataset.st }),
          });
          ctx.toast(`Job moved to ${b.dataset.st.replace('_', ' ')}.`, 'success');
          renderWorkshop(root, ctx);
        };
      });

      body.querySelectorAll('[data-add-line]').forEach((b) => {
        b.onclick = () => {
          const j = jobs.find((x) => x.id === b.dataset.addLine);
          if (!j) return;
          ctx.openModal({
            title: `Add Part or Labor · ${j.job_code} (${j.plate_number})`,
            bodyHtml: `
              <form id="ws-line-form" class="form-grid">
                <div class="form-field"><label>Line Type</label><select class="select" name="kind"><option value="part">Spare Part</option><option value="labor">Mechanic Labor / Service</option></select></div>
                <div class="form-field"><label>Link Inventory Part (optional)</label><select class="select" name="product_id" id="wsl-prod"><option value="">Custom entry</option>${products.map((p) => `<option value="${ctx.esc(p.id)}" data-price="${p.unit_price_cents}">${ctx.esc(p.name)} (Stock: ${p.stock_qty})</option>`).join('')}</select></div>
                <div class="form-field full"><label>Description</label><input class="input" name="description" id="wsl-desc" placeholder="e.g. Oil Filter / Wheel Alignment" /></div>
                <div class="form-field"><label>Qty / Hours</label><input class="input num" type="number" step="0.5" min="0.5" name="quantity" value="1" required /></div>
                <div class="form-field"><label>Unit Price (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0" name="unit_price" id="wsl-price" value="0.00" required /></div>
              </form>
            `,
            footerHtml: `<button class="btn btn-secondary" type="button" id="wsl-c">Cancel</button><button class="btn btn-primary" type="submit" form="ws-line-form">Add Line</button>`,
            onMount: () => {
              document.getElementById('wsl-c').onclick = ctx.closeModal;
              document.getElementById('wsl-prod').onchange = (e) => {
                const opt = e.target.options[e.target.selectedIndex];
                if (opt.value) {
                  document.getElementById('wsl-price').value = ctx.centsToInput(Number(opt.dataset.price || 0));
                  document.getElementById('wsl-desc').value = opt.textContent.split(' (Stock:')[0];
                }
              };
              document.getElementById('ws-line-form').onsubmit = async (e) => {
                e.preventDefault();
                const fd = new FormData(e.target);
                try {
                  await ctx.api(`/modules/workshop/jobs/${j.id}/lines`, {
                    method: 'POST',
                    body: JSON.stringify({
                      kind: fd.get('kind'),
                      product_id: fd.get('product_id') || null,
                      description: fd.get('description'),
                      quantity: parseFloat(fd.get('quantity') || '1'),
                      unit_price_cents: ctx.parseMoneyToCents(fd.get('unit_price')),
                    }),
                  });
                  ctx.toast('Line item added to job card!', 'success');
                  ctx.closeModal();
                  renderWorkshop(root, ctx);
                } catch (err) { ctx.toast(err.message, 'error'); }
              };
            },
          });
        };
      });

      body.querySelectorAll('[data-pay-job]').forEach((b) => {
        b.onclick = () => {
          const j = jobs.find((x) => x.id === b.dataset.payJob);
          if (!j) return;
          ctx.openModal({
            title: `Collect Job Card · ${j.job_code} (${j.plate_number})`,
            bodyHtml: `<div id="ws-pay-box"></div><label style="display:block;margin-top:10px;font-size:13px;"><input type="checkbox" id="ws-deliv" checked /> Mark vehicle Delivered once fully paid</label>`,
            footerHtml: `<button class="btn btn-secondary" id="wsp-c">Cancel</button><button class="btn btn-success" id="wsp-go">Record Payment</button>`,
            onMount: () => {
              const box = document.getElementById('ws-pay-box');
              mountPaymentPicker(box, j.balance_cents, ctx, { allowPartial: true, initialCents: j.balance_cents });
              document.getElementById('wsp-c').onclick = ctx.closeModal;
              document.getElementById('wsp-go').onclick = async () => {
                try {
                  await ctx.api(`/modules/workshop/jobs/${j.id}/pay`, {
                    method: 'POST',
                    body: JSON.stringify({
                      payments: readPaymentPicker(box, ctx),
                      mark_delivered: document.getElementById('ws-deliv').checked,
                    }),
                  });
                  ctx.toast('Workshop payment recorded!', 'success');
                  ctx.closeModal();
                  ctx.state.dashboard = null;
                  renderWorkshop(root, ctx);
                } catch (err) { ctx.toast(err.message, 'error'); }
              };
            },
          });
        };
      });
    } else {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Plate &amp; Vehicle</th><th>Owner</th><th class="text-right">Mileage</th><th class="text-right">Service Visits</th><th class="text-right">Action</th></tr></thead>
          <tbody>
            ${vehicles.length === 0 ? '<tr><td colspan="5"><div class="empty-state"><p>No vehicles registered yet.</p></div></td></tr>' : vehicles.map((v) => `
              <tr>
                <td><strong class="num">${ctx.esc(v.plate_number)}</strong> · ${v.year} ${ctx.esc(v.make)} ${ctx.esc(v.model)}<div style="font-size:12px;color:var(--text-muted);">${ctx.esc(v.color)} ${v.vin ? `· VIN ${ctx.esc(v.vin)}` : ''}</div></td>
                <td><strong>${ctx.esc(v.owner_name)}</strong><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(v.owner_phone)}</div></td>
                <td class="text-right num">${v.mileage_km.toLocaleString()} km</td>
                <td class="text-right num">${v.job_count}</td>
                <td class="text-right"><button class="btn btn-danger btn-sm" data-del-veh="${ctx.esc(v.id)}">Delete</button></td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;

      document.getElementById('ws-new-veh')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Register Customer Vehicle',
          bodyHtml: `
            <form id="ws-v-form" class="form-grid">
              <div class="form-field"><label>Plate Number</label><input class="input" name="plate_number" required placeholder="e.g. KDL 904G" /></div>
              <div class="form-field"><label>Make</label><input class="input" name="make" required placeholder="e.g. Toyota" /></div>
              <div class="form-field"><label>Model</label><input class="input" name="model" required placeholder="e.g. Hilux" /></div>
              <div class="form-field"><label>Year</label><input class="input num" type="number" name="year" value="2020" /></div>
              <div class="form-field"><label>Owner Name</label><input class="input" name="owner_name" required /></div>
              <div class="form-field"><label>Owner Phone</label><input class="input" name="owner_phone" /></div>
              <div class="form-field"><label>Color</label><input class="input" name="color" /></div>
              <div class="form-field"><label>Current Mileage (km)</label><input class="input num" type="number" name="mileage_km" value="0" /></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="wsv-c">Cancel</button><button class="btn btn-primary" type="submit" form="ws-v-form">Register</button>`,
          onMount: () => {
            document.getElementById('wsv-c').onclick = ctx.closeModal;
            document.getElementById('ws-v-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api('/modules/workshop/vehicles', {
                  method: 'POST',
                  body: JSON.stringify({
                    plate_number: fd.get('plate_number'),
                    make: fd.get('make'),
                    model: fd.get('model'),
                    year: parseInt(fd.get('year') || '2020', 10),
                    owner_name: fd.get('owner_name'),
                    owner_phone: fd.get('owner_phone'),
                    color: fd.get('color'),
                    mileage_km: parseInt(fd.get('mileage_km') || '0', 10),
                  }),
                });
                ctx.toast('Vehicle registered!', 'success');
                ctx.closeModal();
                renderWorkshop(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });

      body.querySelectorAll('[data-del-veh]').forEach((b) => {
        b.onclick = async () => {
          try {
            await ctx.api(`/modules/workshop/vehicles/${b.dataset.delVeh}`, { method: 'DELETE' });
            renderWorkshop(root, ctx);
          } catch (err) { ctx.toast(err.message, 'error'); }
        };
      });
    }
  }

  // =========================================================================
  // 17. SCHOOL & TRAINING ACADEMY (academy)
  // =========================================================================

  async function renderAcademy(root, ctx) {
    const overview = await ctx.api('/modules/academy/overview');
    const tab = getActiveTab('academy');
    const k = overview.kpis;
    const courses = overview.courses || [];
    const students = overview.students || [];
    const enrollments = overview.enrollments || [];

    root.innerHTML = `
      <section class="kpi-grid">
        <div class="kpi-card"><span class="kpi-label">Active Courses &amp; Students</span><div class="kpi-value num">${k.active_students}</div><span class="kpi-meta">${k.active_courses} active course(s) · ${k.total_enrollments} enrollment(s)</span></div>
        <div class="kpi-card"><span class="kpi-label">Total Tuition Billed</span><div class="kpi-value num">${ctx.esc(ctx.formatMoney(k.total_billed_cents))}</div><span class="kpi-meta">Net of scholarships &amp; discounts</span></div>
        <div class="kpi-card"><span class="kpi-label">Fees Collected</span><div class="kpi-value num" style="color:var(--emerald);">${ctx.esc(ctx.formatMoney(k.total_collected_cents))}</div><span class="kpi-meta">Posted to Cash/M-Pesa/Bank</span></div>
        <div class="kpi-card"><span class="kpi-label">Outstanding Fee Balance</span><div class="kpi-value num" style="color:${k.outstanding_fees_cents > 0 ? 'var(--rose)' : 'var(--emerald)'};">${ctx.esc(ctx.formatMoney(k.outstanding_fees_cents))}</div><span class="kpi-meta">Unpaid termly balances</span></div>
      </section>

      <div class="toolbar">
        <div class="sub-tabs">
          <button data-edtab="enrollments" class="${tab === 'enrollments' ? 'active' : ''}">Enrollments &amp; Fees (${enrollments.length})</button>
          <button data-edtab="courses" class="${tab === 'courses' ? 'active' : ''}">Courses (${courses.length})</button>
          <button data-edtab="students" class="${tab === 'students' ? 'active' : ''}">Students (${students.length})</button>
          <button data-edtab="attendance" class="${tab === 'attendance' ? 'active' : ''}">Attendance (${overview.attendance.length})</button>
        </div>
        <div>
          ${tab === 'enrollments' ? `<button class="btn btn-primary btn-sm" id="ed-new-enr" ${courses.length === 0 || students.length === 0 ? 'disabled' : ''}>+ Enroll Student</button>` : ''}
          ${tab === 'courses' ? '<button class="btn btn-primary btn-sm" id="ed-new-crs">+ Add Course</button>' : ''}
          ${tab === 'students' ? '<button class="btn btn-primary btn-sm" id="ed-new-stu">+ Register Student</button>' : ''}
          ${tab === 'attendance' ? `<button class="btn btn-primary btn-sm" id="ed-new-att" ${enrollments.length === 0 ? 'disabled' : ''}>+ Mark Class Attendance</button>` : ''}
        </div>
      </div>
      <div id="ed-body"></div>
    `;

    root.querySelectorAll('[data-edtab]').forEach((b) => {
      b.onclick = () => { setActiveTab('academy', b.dataset.edtab); renderAcademy(root, ctx); };
    });

    const body = document.getElementById('ed-body');
    if (tab === 'enrollments') {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Student</th><th>Course &amp; Term</th><th class="text-right">Net Tuition</th><th class="text-right">Paid</th><th class="text-right">Balance</th><th class="text-right">Action</th></tr></thead>
          <tbody>
            ${enrollments.length === 0 ? '<tr><td colspan="6"><div class="empty-state"><p>No student enrollments yet.</p></div></td></tr>' : enrollments.map((e) => `
              <tr>
                <td><strong>${ctx.esc(e.student_name)}</strong><div class="num" style="font-size:12px;color:var(--text-muted);">Enrolled ${ctx.esc(e.enrolled_date)}</div></td>
                <td><strong>${ctx.esc(e.course_title)}</strong><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(e.term_label)}</div></td>
                <td class="text-right num">${ctx.esc(ctx.formatMoney(e.net_fee_cents))}</td>
                <td class="text-right num" style="color:var(--emerald);font-weight:700;">${ctx.esc(ctx.formatMoney(e.paid_cents))}</td>
                <td class="text-right num" style="font-weight:700;color:${e.balance_cents > 0 ? 'var(--rose)' : 'var(--emerald)'};">${ctx.esc(ctx.formatMoney(e.balance_cents))}</td>
                <td class="text-right">${e.balance_cents > 0 ? `<button class="btn btn-success btn-sm" data-pay-fee="${ctx.esc(e.id)}">Collect Fee</button>` : '<span class="badge badge-emerald">Cleared</span>'}</td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;

      document.getElementById('ed-new-enr')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Enroll Student in Course',
          bodyHtml: `
            <form id="ed-enr-form" class="form-grid">
              <div class="form-field full"><label>Course / Cohort</label><select class="select" name="course_id" id="ee-crs" required>${courses.map((c) => `<option value="${ctx.esc(c.id)}" data-fee="${c.fee_cents}">${ctx.esc(c.code)} — ${ctx.esc(c.title)} (${ctx.esc(ctx.formatMoney(c.fee_cents))})</option>`).join('')}</select></div>
              <div class="form-field full"><label>Student</label><select class="select" name="student_id" required>${students.map((s) => `<option value="${ctx.esc(s.id)}">${ctx.esc(s.student_code)} — ${ctx.esc(s.full_name)}</option>`).join('')}</select></div>
              <div class="form-field full"><label>Scholarship / Discount (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0" name="discount" id="ee-disc" value="0.00" /></div>
              <div class="form-field full" id="ee-pay-box"></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="ee-c">Cancel</button><button class="btn btn-primary" type="submit" form="ed-enr-form">Complete Enrollment</button>`,
          onMount: () => {
            document.getElementById('ee-c').onclick = ctx.closeModal;
            const box = document.getElementById('ee-pay-box');
            const crs = document.getElementById('ee-crs');
            const disc = document.getElementById('ee-disc');
            const sync = () => {
              const fee = Number(crs.options[crs.selectedIndex]?.dataset.fee || 0);
              const net = Math.max(0, fee - ctx.parseMoneyToCents(disc.value));
              mountPaymentPicker(box, net, ctx, { allowPartial: true, initialCents: net });
            };
            sync();
            crs.onchange = sync;
            disc.oninput = sync;
            document.getElementById('ed-enr-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api('/modules/academy/enrollments', {
                  method: 'POST',
                  body: JSON.stringify({
                    course_id: fd.get('course_id'),
                    student_id: fd.get('student_id'),
                    discount_cents: ctx.parseMoneyToCents(fd.get('discount')),
                    payments: readPaymentPicker(box, ctx),
                  }),
                });
                ctx.toast('Student enrolled!', 'success');
                ctx.closeModal();
                ctx.state.dashboard = null;
                renderAcademy(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });

      body.querySelectorAll('[data-pay-fee]').forEach((b) => {
        b.onclick = () => {
          const enr = enrollments.find((x) => x.id === b.dataset.payFee);
          if (!enr) return;
          ctx.openModal({
            title: `Collect Tuition Fee · ${enr.student_name}`,
            bodyHtml: `<div style="margin-bottom:10px;font-size:13px;">Course: <strong>${ctx.esc(enr.course_title)}</strong> · Balance: <strong class="num">${ctx.esc(ctx.formatMoney(enr.balance_cents))}</strong></div><div id="ef-pay-box"></div>`,
            footerHtml: `<button class="btn btn-secondary" id="ef-c">Cancel</button><button class="btn btn-success" id="ef-go">Record Fee Payment</button>`,
            onMount: () => {
              const box = document.getElementById('ef-pay-box');
              mountPaymentPicker(box, enr.balance_cents, ctx, { allowPartial: true, initialCents: enr.balance_cents });
              document.getElementById('ef-c').onclick = ctx.closeModal;
              document.getElementById('ef-go').onclick = async () => {
                try {
                  await ctx.api(`/modules/academy/enrollments/${enr.id}/pay-fee`, {
                    method: 'POST',
                    body: JSON.stringify({ payments: readPaymentPicker(box, ctx) }),
                  });
                  ctx.toast('Tuition fee recorded!', 'success');
                  ctx.closeModal();
                  ctx.state.dashboard = null;
                  renderAcademy(root, ctx);
                } catch (err) { ctx.toast(err.message, 'error'); }
              };
            },
          });
        };
      });
    } else if (tab === 'courses') {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Course</th><th>Instructor &amp; Schedule</th><th>Seats</th><th class="text-right">Tuition Fee</th><th class="text-right">Action</th></tr></thead>
          <tbody>
            ${courses.length === 0 ? '<tr><td colspan="5"><div class="empty-state"><p>No courses created yet.</p></div></td></tr>' : courses.map((c) => `
              <tr>
                <td><strong>${ctx.esc(c.title)}</strong><div class="num" style="font-size:12px;color:var(--text-muted);">${ctx.esc(c.code)} · ${ctx.esc(c.term_label)}</div></td>
                <td>${ctx.esc(c.instructor_name || 'TBA')}<div style="font-size:12px;color:var(--text-muted);">${ctx.esc(c.schedule_text)}</div></td>
                <td class="num">${c.enrolled_count} / ${c.capacity}</td>
                <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(c.fee_cents))}</td>
                <td class="text-right"><button class="btn btn-danger btn-sm" data-del-crs="${ctx.esc(c.id)}">Delete</button></td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;

      document.getElementById('ed-new-crs')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Create Course / Cohort',
          bodyHtml: `
            <form id="ed-crs-form" class="form-grid">
              <div class="form-field"><label>Course Title</label><input class="input" name="title" required placeholder="e.g. Data Analytics Certificate" /></div>
              <div class="form-field"><label>Course Code (optional)</label><input class="input" name="code" placeholder="e.g. DA-101" /></div>
              <div class="form-field"><label>Instructor</label><input class="input" name="instructor_name" /></div>
              <div class="form-field"><label>Term / Cohort</label><input class="input" name="term_label" value="Term 1 2026" /></div>
              <div class="form-field"><label>Tuition Fee (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0" name="fee" required /></div>
              <div class="form-field"><label>Seat Capacity</label><input class="input num" type="number" min="1" name="capacity" value="30" /></div>
              <div class="form-field full"><label>Class Schedule</label><input class="input" name="schedule_text" placeholder="e.g. Tue & Thu 5:30 PM – 8:00 PM" /></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="ec-c">Cancel</button><button class="btn btn-primary" type="submit" form="ed-crs-form">Create Course</button>`,
          onMount: () => {
            document.getElementById('ec-c').onclick = ctx.closeModal;
            document.getElementById('ed-crs-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api('/modules/academy/courses', {
                  method: 'POST',
                  body: JSON.stringify({
                    title: fd.get('title'),
                    code: fd.get('code'),
                    instructor_name: fd.get('instructor_name'),
                    term_label: fd.get('term_label'),
                    fee_cents: ctx.parseMoneyToCents(fd.get('fee')),
                    capacity: parseInt(fd.get('capacity') || '30', 10),
                    schedule_text: fd.get('schedule_text'),
                  }),
                });
                ctx.toast('Course created!', 'success');
                ctx.closeModal();
                renderAcademy(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });

      body.querySelectorAll('[data-del-crs]').forEach((b) => {
        b.onclick = async () => {
          try {
            await ctx.api(`/modules/academy/courses/${b.dataset.delCrs}`, { method: 'DELETE' });
            renderAcademy(root, ctx);
          } catch (err) { ctx.toast(err.message, 'error'); }
        };
      });
    } else if (tab === 'students') {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Student</th><th>Guardian / Sponsor</th><th>Contact</th><th>Status</th><th class="text-right">Action</th></tr></thead>
          <tbody>
            ${students.length === 0 ? '<tr><td colspan="5"><div class="empty-state"><p>No students registered yet.</p></div></td></tr>' : students.map((s) => `
              <tr>
                <td><strong>${ctx.esc(s.full_name)}</strong><div class="num" style="font-size:12px;color:var(--text-muted);">${ctx.esc(s.student_code)}</div></td>
                <td>${ctx.esc(s.guardian_name || 'Self')}</td>
                <td>${ctx.esc(s.phone)}<div style="font-size:12px;color:var(--text-muted);">${ctx.esc(s.email)}</div></td>
                <td>${badge(s.status)}</td>
                <td class="text-right"><button class="btn btn-danger btn-sm" data-del-stu="${ctx.esc(s.id)}">Delete</button></td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;

      document.getElementById('ed-new-stu')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Register Student',
          bodyHtml: `
            <form id="ed-stu-form" class="form-grid">
              <div class="form-field"><label>Student Full Name</label><input class="input" name="full_name" required /></div>
              <div class="form-field"><label>Parent / Guardian / Sponsor</label><input class="input" name="guardian_name" /></div>
              <div class="form-field"><label>Phone</label><input class="input" name="phone" /></div>
              <div class="form-field"><label>Email</label><input class="input" type="email" name="email" /></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="es-c">Cancel</button><button class="btn btn-primary" type="submit" form="ed-stu-form">Register</button>`,
          onMount: () => {
            document.getElementById('es-c').onclick = ctx.closeModal;
            document.getElementById('ed-stu-form').onsubmit = async (e) => {
              e.preventDefault();
              try {
                await ctx.api('/modules/academy/students', {
                  method: 'POST',
                  body: JSON.stringify(Object.fromEntries(new FormData(e.target).entries())),
                });
                ctx.toast('Student registered!', 'success');
                ctx.closeModal();
                renderAcademy(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });

      body.querySelectorAll('[data-del-stu]').forEach((b) => {
        b.onclick = async () => {
          try {
            await ctx.api(`/modules/academy/students/${b.dataset.delStu}`, { method: 'DELETE' });
            renderAcademy(root, ctx);
          } catch (err) { ctx.toast(err.message, 'error'); }
        };
      });
    } else {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Date</th><th>Course</th><th>Student</th><th>Attendance</th><th>Notes</th></tr></thead>
          <tbody>
            ${overview.attendance.length === 0 ? '<tr><td colspan="5"><div class="empty-state"><p>No class attendance sessions recorded yet.</p></div></td></tr>' : overview.attendance.map((a) => `
              <tr>
                <td class="num">${ctx.esc(a.session_date)}</td>
                <td><strong>${ctx.esc(a.course_title)}</strong></td>
                <td>${ctx.esc(a.student_name)}</td>
                <td>${badge(a.status)}</td>
                <td>${ctx.esc(a.notes || '—')}</td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;

      document.getElementById('ed-new-att')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Mark Class Attendance Register',
          bodyHtml: `
            <div class="form-grid" style="margin-bottom:12px;">
              <div class="form-field"><label>Course</label><select class="select" id="att-crs">${courses.map((c) => `<option value="${ctx.esc(c.id)}">${ctx.esc(c.title)}</option>`).join('')}</select></div>
              <div class="form-field"><label>Session Date</label><input class="input" type="date" id="att-dt" value="${ctx.todayIso()}" /></div>
            </div>
            <div id="att-roster"></div>
          `,
          footerHtml: `<button class="btn btn-secondary" id="ea-c">Cancel</button><button class="btn btn-primary" id="ea-go">Save Attendance</button>`,
          onMount: () => {
            const crsEl = document.getElementById('att-crs');
            const rosterEl = document.getElementById('att-roster');
            const renderRoster = () => {
              const list = enrollments.filter((e) => e.course_id === crsEl.value);
              rosterEl.innerHTML = list.length === 0
                ? '<div style="font-size:13px;color:var(--text-muted);">No students enrolled in this course.</div>'
                : list.map((e) => `
                  <div style="display:flex;justify-content:space-between;align-items:center;padding:8px 0;border-bottom:1px solid var(--border);">
                    <strong>${ctx.esc(e.student_name)}</strong>
                    <select class="select" style="width:130px;" data-att-stu="${ctx.esc(e.student_id)}">
                      <option value="present" selected>Present</option>
                      <option value="late">Late</option>
                      <option value="absent">Absent</option>
                    </select>
                  </div>`).join('');
            };
            renderRoster();
            crsEl.onchange = renderRoster;
            document.getElementById('ea-c').onclick = ctx.closeModal;
            document.getElementById('ea-go').onclick = async () => {
              const records = Array.from(rosterEl.querySelectorAll('[data-att-stu]')).map((el) => ({
                student_id: el.dataset.attStu,
                status: el.value,
              }));
              try {
                await ctx.api('/modules/academy/attendance', {
                  method: 'POST',
                  body: JSON.stringify({
                    course_id: crsEl.value,
                    session_date: document.getElementById('att-dt').value,
                    records,
                  }),
                });
                ctx.toast('Class attendance saved!', 'success');
                ctx.closeModal();
                renderAcademy(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });
    }
  }

  // =========================================================================
  // 18. EVENTS & VENUE TICKETING (events)
  // =========================================================================

  function openTicketPassModal(t, ctx) {
    if (window.BizzyDocStudio) {
      window.BizzyDocStudio.openDocumentPrintModal('ticket_pass', t, ctx, {
        title: `Event Pass · ${t.ticket_code}`,
      });
      return;
    }
    const s = ctx.state.settings;
    ctx.openModal({
      title: `Event Pass · ${t.ticket_code}`,
      bodyHtml: `
        <div class="invoice-sheet" style="padding:24px;text-align:center;">
          <div style="font-size:12px;font-weight:700;letter-spacing:1px;color:#0284c7;">${ctx.esc(s.company_name.toUpperCase())} · OFFICIAL PASS</div>
          <h2 style="margin:8px 0 4px;">${ctx.esc(t.event_title)}</h2>
          <div style="font-size:14px;color:#475569;margin-bottom:16px;">${ctx.esc(t.tier_name)} · Admit ${t.quantity}</div>
          <div class="num" style="display:inline-block;padding:12px 22px;border:2px dashed #0284c7;border-radius:10px;font-size:20px;font-weight:800;letter-spacing:2px;margin-bottom:14px;">${ctx.esc(t.ticket_code)}</div>
          <div style="font-size:13.5px;"><strong>Attendee:</strong> ${ctx.esc(t.attendee_name)}</div>
          <div style="font-size:12.5px;color:#64748b;margin-top:4px;">Paid ${ctx.esc(ctx.formatMoney(t.total_cents))} (${ctx.esc(t.payment_summary)})</div>
        </div>
      `,
      footerHtml: `<button class="btn btn-secondary" id="ep-close">Close</button><button class="btn btn-primary" id="ep-print">Print Pass</button>`,
      onMount: () => {
        document.getElementById('ep-close').onclick = ctx.closeModal;
        document.getElementById('ep-print').onclick = () => window.print();
      },
    });
  }

  async function renderEvents(root, ctx) {
    const overview = await ctx.api('/modules/events/overview');
    const tab = getActiveTab('events');
    const k = overview.kpis;
    const events = overview.events || [];

    root.innerHTML = `
      <section class="kpi-grid">
        <div class="kpi-card"><span class="kpi-label">Active Events</span><div class="kpi-value num">${k.active_events}</div><span class="kpi-meta">${k.total_events} total event(s)</span></div>
        <div class="kpi-card"><span class="kpi-label">Tickets Sold &amp; Checked In</span><div class="kpi-value num">${k.tickets_sold}</div><span class="kpi-meta">${k.checked_in} checked in at gate</span></div>
        <div class="kpi-card"><span class="kpi-label">Gross Ticket Sales</span><div class="kpi-value num" style="color:var(--emerald);">${ctx.esc(ctx.formatMoney(k.gross_revenue_cents))}</div><span class="kpi-meta">Vendor costs: ${ctx.esc(ctx.formatMoney(k.total_expenses_cents))}</span></div>
        <div class="kpi-card"><span class="kpi-label">Net Events P&amp;L</span><div class="kpi-value num" style="color:${k.net_profit_cents >= 0 ? 'var(--emerald)' : 'var(--rose)'};">${ctx.esc(ctx.formatMoney(k.net_profit_cents))}</div><span class="kpi-meta">Revenue minus vendor spend</span></div>
      </section>

      <div class="toolbar">
        <div class="sub-tabs">
          <button data-evtab="events" class="${tab === 'events' ? 'active' : ''}">Events &amp; P&amp;L (${events.length})</button>
          <button data-evtab="tickets" class="${tab === 'tickets' ? 'active' : ''}">Tickets &amp; Gate Check-In (${overview.tickets.length})</button>
          <button data-evtab="expenses" class="${tab === 'expenses' ? 'active' : ''}">Vendor Expenses (${overview.expenses.length})</button>
        </div>
        <div>
          ${tab === 'events' ? '<button class="btn btn-primary btn-sm" id="ev-new-ev">+ Create Event</button>' : ''}
          ${tab === 'tickets' ? `<button class="btn btn-primary btn-sm" id="ev-sell-tkt" ${events.length === 0 ? 'disabled' : ''}>+ Issue / Sell Ticket</button>` : ''}
          ${tab === 'expenses' ? `<button class="btn btn-primary btn-sm" id="ev-new-exp" ${events.length === 0 ? 'disabled' : ''}>+ Log Vendor Expense</button>` : ''}
        </div>
      </div>
      <div id="ev-body"></div>
    `;

    root.querySelectorAll('[data-evtab]').forEach((b) => {
      b.onclick = () => { setActiveTab('events', b.dataset.evtab); renderEvents(root, ctx); };
    });

    const body = document.getElementById('ev-body');
    if (tab === 'events') {
      body.innerHTML = events.length === 0
        ? '<div class="card"><div class="empty-state"><h3>No events created yet</h3><p>Create an event with ticket tiers (Early Bird, Regular, VIP) to sell passes and track per-event profit.</p></div></div>'
        : events.map((ev) => `
          <div class="card" style="margin-bottom:14px;">
            <div class="card-header" style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:10px;">
              <div>
                <strong>${ctx.esc(ev.title)}</strong> ${badge(ev.status)}
                <div class="num" style="font-size:12px;color:var(--text-muted);">${ctx.esc(ev.event_code)} · ${ctx.esc(ev.event_date)} ${ctx.esc(ev.start_time)} · ${ctx.esc(ev.venue || 'Venue TBA')} · Sold ${ev.tickets_sold}/${ev.capacity} (${ev.checked_in_count} checked in)</div>
              </div>
              <div style="display:flex;gap:8px;align-items:center;flex-wrap:wrap;">
                <span class="num" style="font-size:13px;font-weight:700;color:${ev.net_profit_cents >= 0 ? 'var(--emerald)' : 'var(--rose)'};">Net P&amp;L: ${ctx.esc(ctx.formatMoney(ev.net_profit_cents))}</span>
                <button class="btn btn-secondary btn-sm" data-add-tier="${ctx.esc(ev.id)}">+ Add Tier</button>
                <button class="btn btn-danger btn-sm" data-del-ev="${ctx.esc(ev.id)}">Delete</button>
              </div>
            </div>
            <div class="table-wrap"><table>
              <thead><tr><th>Ticket Tier</th><th class="text-right">Price</th><th class="text-right">Sold / Cap</th><th class="text-right">Remaining</th></tr></thead>
              <tbody>
                ${ev.tiers.length === 0 ? '<tr><td colspan="4" style="color:var(--text-muted);">No ticket tiers yet. Click + Add Tier.</td></tr>' : ev.tiers.map((t) => `
                  <tr>
                    <td><strong>${ctx.esc(t.name)}</strong></td>
                    <td class="text-right num" style="font-weight:700;">${ctx.esc(ctx.formatMoney(t.price_cents))}</td>
                    <td class="text-right num">${t.sold_count} / ${t.capacity}</td>
                    <td class="text-right num">${t.remaining}</td>
                  </tr>`).join('')}
              </tbody>
            </table></div>
          </div>
        `).join('');

      document.getElementById('ev-new-ev')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Create New Event',
          bodyHtml: `
            <form id="ev-form" class="form-grid">
              <div class="form-field full"><label>Event Title</label><input class="input" name="title" required placeholder="e.g. Coastal Jazz & Food Festival" /></div>
              <div class="form-field"><label>Venue</label><input class="input" name="venue" placeholder="Hall / Park / Hotel" /></div>
              <div class="form-field"><label>Event Date</label><input class="input" type="date" name="event_date" value="${ctx.addDaysIso(14)}" required /></div>
              <div class="form-field"><label>Start Time</label><input class="input" name="start_time" value="18:00" /></div>
              <div class="form-field"><label>Total Capacity</label><input class="input num" type="number" min="1" name="capacity" value="200" /></div>
              <div class="form-field full"><label>Default General Admission Price (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0" name="default_price" value="1500.00" /></div>
              <div class="form-field full"><label>Description</label><input class="input" name="description" /></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="ev-c">Cancel</button><button class="btn btn-primary" type="submit" form="ev-form">Create Event</button>`,
          onMount: () => {
            document.getElementById('ev-c').onclick = ctx.closeModal;
            document.getElementById('ev-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api('/modules/events/events', {
                  method: 'POST',
                  body: JSON.stringify({
                    title: fd.get('title'),
                    venue: fd.get('venue'),
                    event_date: fd.get('event_date'),
                    start_time: fd.get('start_time'),
                    capacity: parseInt(fd.get('capacity') || '100', 10),
                    default_tier_price_cents: ctx.parseMoneyToCents(fd.get('default_price')),
                    description: fd.get('description'),
                  }),
                });
                ctx.toast('Event created!', 'success');
                ctx.closeModal();
                renderEvents(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });

      body.querySelectorAll('[data-add-tier]').forEach((b) => {
        b.onclick = () => {
          ctx.openModal({
            title: 'Add Ticket Tier',
            bodyHtml: `
              <form id="ev-tr-form" class="form-grid">
                <div class="form-field full"><label>Tier Name</label><input class="input" name="name" required placeholder="e.g. VIP Table / Early Bird" /></div>
                <div class="form-field"><label>Price (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0" name="price" required /></div>
                <div class="form-field"><label>Tier Capacity</label><input class="input num" type="number" min="1" name="capacity" value="50" required /></div>
              </form>
            `,
            footerHtml: `<button class="btn btn-secondary" type="button" id="et-c">Cancel</button><button class="btn btn-primary" type="submit" form="ev-tr-form">Add Tier</button>`,
            onMount: () => {
              document.getElementById('et-c').onclick = ctx.closeModal;
              document.getElementById('ev-tr-form').onsubmit = async (e) => {
                e.preventDefault();
                const fd = new FormData(e.target);
                try {
                  await ctx.api(`/modules/events/events/${b.dataset.addTier}/tiers`, {
                    method: 'POST',
                    body: JSON.stringify({
                      name: fd.get('name'),
                      price_cents: ctx.parseMoneyToCents(fd.get('price')),
                      capacity: parseInt(fd.get('capacity') || '50', 10),
                    }),
                  });
                  ctx.toast('Ticket tier added!', 'success');
                  ctx.closeModal();
                  renderEvents(root, ctx);
                } catch (err) { ctx.toast(err.message, 'error'); }
              };
            },
          });
        };
      });

      body.querySelectorAll('[data-del-ev]').forEach((b) => {
        b.onclick = async () => {
          if (!confirm('Delete this event and its tickets?')) return;
          await ctx.api(`/modules/events/events/${b.dataset.delEv}`, { method: 'DELETE' });
          renderEvents(root, ctx);
        };
      });
    } else if (tab === 'tickets') {
      body.innerHTML = `
        <div class="card" style="padding:14px;margin-bottom:14px;">
          <form id="ev-checkin-form" style="display:flex;gap:10px;align-items:center;flex-wrap:wrap;">
            <strong style="font-size:13px;">Gate Check-In Validator:</strong>
            <input class="input num" id="ev-ci-code" style="flex:1;min-width:220px;" placeholder="Enter or scan ticket code (e.g. BZY-EVT-...)" required />
            <button class="btn btn-success btn-sm" type="submit">Validate &amp; Check In</button>
          </form>
        </div>
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Pass Code</th><th>Event &amp; Tier</th><th>Attendee</th><th class="text-right">Qty / Total</th><th>Gate Status</th><th class="text-right">Action</th></tr></thead>
          <tbody>
            ${overview.tickets.length === 0 ? '<tr><td colspan="6"><div class="empty-state"><p>No tickets issued yet.</p></div></td></tr>' : overview.tickets.map((t) => `
              <tr>
                <td class="num" style="font-weight:700;">${ctx.esc(t.ticket_code)}</td>
                <td><strong>${ctx.esc(t.event_title)}</strong><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(t.tier_name)}</div></td>
                <td><strong>${ctx.esc(t.attendee_name)}</strong><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(t.attendee_phone)}</div></td>
                <td class="text-right num"><strong>${t.quantity}x</strong> · ${ctx.esc(ctx.formatMoney(t.total_cents))}</td>
                <td>${t.checked_in ? '<span class="badge badge-emerald">Checked In</span>' : '<span class="badge badge-amber">Not Checked In</span>'}</td>
                <td class="text-right">
                  ${!t.checked_in ? `<button class="btn btn-success btn-sm" data-ci-tkt="${ctx.esc(t.ticket_code)}">Check In</button>` : ''}
                  <button class="btn btn-secondary btn-sm" data-pass-tkt="${ctx.esc(t.id)}">Pass</button>
                </td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;

      document.getElementById('ev-checkin-form').onsubmit = async (e) => {
        e.preventDefault();
        const code = document.getElementById('ev-ci-code').value.trim();
        try {
          const res = await ctx.api('/modules/events/tickets/check-in', {
            method: 'POST',
            body: JSON.stringify({ ticket_code: code }),
          });
          ctx.toast(`Checked in: ${res.attendee_name} (${res.tier_name} x${res.quantity})!`, 'success');
          renderEvents(root, ctx);
        } catch (err) { ctx.toast(err.message, 'error'); }
      };

      body.querySelectorAll('[data-ci-tkt]').forEach((b) => {
        b.onclick = async () => {
          try {
            await ctx.api('/modules/events/tickets/check-in', {
              method: 'POST',
              body: JSON.stringify({ ticket_code: b.dataset.ciTkt }),
            });
            ctx.toast('Attendee checked in!', 'success');
            renderEvents(root, ctx);
          } catch (err) { ctx.toast(err.message, 'error'); }
        };
      });

      body.querySelectorAll('[data-pass-tkt]').forEach((b) => {
        b.onclick = () => {
          const t = overview.tickets.find((x) => x.id === b.dataset.passTkt);
          if (t) openTicketPassModal(t, ctx);
        };
      });

      document.getElementById('ev-sell-tkt')?.addEventListener('click', () => {
        const allTiers = events.flatMap((ev) => ev.tiers.map((t) => ({ ...t, event_title: ev.title })));
        if (allTiers.length === 0) {
          ctx.toast('Add at least one ticket tier to an event first.', 'error');
          return;
        }
        ctx.openModal({
          title: 'Issue / Sell Event Ticket',
          bodyHtml: `
            <form id="ev-sell-form" class="form-grid">
              <div class="form-field full"><label>Event &amp; Ticket Tier</label><select class="select" name="tier_key" id="es-tier" required>${allTiers.map((t) => `<option value="${ctx.esc(t.event_id)}|${ctx.esc(t.id)}" data-price="${t.price_cents}">${ctx.esc(t.event_title)} — ${ctx.esc(t.name)} (${ctx.esc(ctx.formatMoney(t.price_cents))}, ${t.remaining} left)</option>`).join('')}</select></div>
              <div class="form-field"><label>Attendee Name</label><input class="input" name="attendee_name" required /></div>
              <div class="form-field"><label>Phone</label><input class="input" name="attendee_phone" /></div>
              <div class="form-field full"><label>Quantity</label><input class="input num" type="number" min="1" name="quantity" id="es-qty" value="1" required /></div>
              <div class="form-field full" id="es-pay-box"></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="esl-c">Cancel</button><button class="btn btn-success" type="submit" form="ev-sell-form">Issue Ticket Pass</button>`,
          onMount: () => {
            document.getElementById('esl-c').onclick = ctx.closeModal;
            const box = document.getElementById('es-pay-box');
            const tEl = document.getElementById('es-tier');
            const qEl = document.getElementById('es-qty');
            const sync = () => {
              const p = Number(tEl.options[tEl.selectedIndex]?.dataset.price || 0);
              const q = Math.max(1, parseInt(qEl.value || '1', 10));
              mountPaymentPicker(box, p * q, ctx);
            };
            sync();
            tEl.onchange = sync;
            qEl.oninput = sync;
            document.getElementById('ev-sell-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              const [eventId, tierId] = String(fd.get('tier_key')).split('|');
              try {
                const issued = await ctx.api(`/modules/events/events/${eventId}/sell-tickets`, {
                  method: 'POST',
                  body: JSON.stringify({
                    tier_id: tierId,
                    attendee_name: fd.get('attendee_name'),
                    attendee_phone: fd.get('attendee_phone'),
                    quantity: Math.max(1, parseInt(fd.get('quantity') || '1', 10)),
                    payments: readPaymentPicker(box, ctx),
                  }),
                });
                ctx.toast(`Ticket ${issued.ticket_code} issued!`, 'success');
                ctx.closeModal();
                ctx.state.dashboard = null;
                await renderEvents(root, ctx);
                openTicketPassModal(issued, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });
    } else {
      body.innerHTML = `
        <div class="card"><div class="table-wrap"><table>
          <thead><tr><th>Date</th><th>Event</th><th>Vendor &amp; Description</th><th>Account</th><th class="text-right">Amount</th></tr></thead>
          <tbody>
            ${overview.expenses.length === 0 ? '<tr><td colspan="5"><div class="empty-state"><p>No vendor expenses logged yet.</p></div></td></tr>' : overview.expenses.map((x) => `
              <tr>
                <td class="num">${ctx.esc(x.expense_date)}</td>
                <td><strong>${ctx.esc(x.event_title)}</strong></td>
                <td><strong>${ctx.esc(x.vendor_name || x.category)}</strong><div style="font-size:12px;color:var(--text-muted);">${ctx.esc(x.description)}</div></td>
                <td><span class="badge badge-muted">${ctx.esc(x.account)}</span></td>
                <td class="text-right num" style="color:var(--rose);font-weight:700;">${ctx.esc(ctx.formatMoney(x.amount_cents))}</td>
              </tr>`).join('')}
          </tbody>
        </table></div></div>
      `;

      document.getElementById('ev-new-exp')?.addEventListener('click', () => {
        ctx.openModal({
          title: 'Log Event Vendor Expense (Books to Ledger)',
          bodyHtml: `
            <form id="ev-exp-form" class="form-grid">
              <div class="form-field full"><label>Event</label><select class="select" name="event_id" required>${events.map((ev) => `<option value="${ctx.esc(ev.id)}">${ctx.esc(ev.title)}</option>`).join('')}</select></div>
              <div class="form-field"><label>Category</label><input class="input" name="category" value="Venue & Catering" /></div>
              <div class="form-field"><label>Vendor Name</label><input class="input" name="vendor_name" /></div>
              <div class="form-field full"><label>Description</label><input class="input" name="description" required placeholder="e.g. Sound system rental & DJ" /></div>
              <div class="form-field"><label>Amount (${ctx.esc(ctx.state.settings.currency_symbol)})</label><input class="input num" type="number" step="0.01" min="0.01" name="amount" required /></div>
              <div class="form-field"><label>Paid From</label><select class="select" name="account"><option value="Bank">Bank</option><option value="Mpesa">M-Pesa</option><option value="Cash">Cash</option></select></div>
            </form>
          `,
          footerHtml: `<button class="btn btn-secondary" type="button" id="evx-c">Cancel</button><button class="btn btn-primary" type="submit" form="ev-exp-form">Book Expense</button>`,
          onMount: () => {
            document.getElementById('evx-c').onclick = ctx.closeModal;
            document.getElementById('ev-exp-form').onsubmit = async (e) => {
              e.preventDefault();
              const fd = new FormData(e.target);
              try {
                await ctx.api(`/modules/events/events/${fd.get('event_id')}/expenses`, {
                  method: 'POST',
                  body: JSON.stringify({
                    category: fd.get('category'),
                    vendor_name: fd.get('vendor_name'),
                    description: fd.get('description'),
                    amount_cents: ctx.parseMoneyToCents(fd.get('amount')),
                    account: fd.get('account'),
                  }),
                });
                ctx.toast('Event expense booked!', 'success');
                ctx.closeModal();
                ctx.state.dashboard = null;
                renderEvents(root, ctx);
              } catch (err) { ctx.toast(err.message, 'error'); }
            };
          },
        });
      });
    }
  }

  // Register all 4 industry vertical modules
  BM.registerModule({
    id: 'clinic',
    name: 'Clinic & Pharmacy',
    shortName: 'Clinic',
    tagline: 'Patient profiles, clinical visits, batch/expiry pharmacy dispensing & insurance co-pay billing',
    accent: 'linear-gradient(135deg, #059669 0%, #10b981 55%, #06b6d4 100%)',
    subNav: [
      { id: 'visits', label: 'Visits & Billing' },
      { id: 'patients', label: 'Patients' },
      { id: 'pharmacy', label: 'Pharmacy Batches' },
    ],
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 2v20M2 12h20"/><rect x="4" y="4" width="16" height="16" rx="3"/></svg>',
  }, 'visits', renderClinic);

  BM.registerModule({
    id: 'workshop',
    name: 'Auto Garage & Workshop',
    shortName: 'Auto Workshop',
    tagline: 'Vehicle registry, bay job cards, spare parts stock deduction, mechanic labor & service history',
    accent: 'linear-gradient(135deg, #334155 0%, #0284c7 55%, #38bdf8 100%)',
    subNav: [
      { id: 'jobs', label: 'Job Cards' },
      { id: 'vehicles', label: 'Vehicles' },
    ],
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.85 1 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>',
  }, 'jobs', renderWorkshop);

  BM.registerModule({
    id: 'academy',
    name: 'School & Training Academy',
    shortName: 'Academy',
    tagline: 'Courses & cohorts, student enrollments, termly tuition installments & class attendance register',
    accent: 'linear-gradient(135deg, #2563eb 0%, #7c3aed 55%, #a855f7 100%)',
    subNav: [
      { id: 'enrollments', label: 'Enrollments & Fees' },
      { id: 'courses', label: 'Courses' },
      { id: 'students', label: 'Students' },
      { id: 'attendance', label: 'Attendance' },
    ],
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M22 10v6M2 10l10-5 10 5-10 5z"/><path d="M6 12v5c3 3 9 3 12 0v-5"/></svg>',
  }, 'enrollments', renderAcademy);

  BM.registerModule({
    id: 'events',
    name: 'Events & Venue Ticketing',
    shortName: 'Events',
    tagline: 'Tiered ticket sales with capacity limits, printable check-in passes, vendor costs & event P&L',
    accent: 'linear-gradient(135deg, #db2777 0%, #e11d48 55%, #f97316 100%)',
    subNav: [
      { id: 'events', label: 'Events & P&L' },
      { id: 'tickets', label: 'Tickets & Check-In' },
      { id: 'expenses', label: 'Vendor Expenses' },
    ],
    icon: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M2 9a3 3 0 0 1 0 6v2a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-2a3 3 0 0 1 0-6V7a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2Z"/><path d="M13 5v2M13 17v2M13 11v2"/></svg>',
  }, 'events', renderEvents);
})();
