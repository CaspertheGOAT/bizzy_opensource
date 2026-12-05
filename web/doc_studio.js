(() => {
  'use strict';

  // =========================================================================
  // BIZZY DOCUMENT STUDIO — Visual Drag-and-Drop Document & PDF Layout Engine
  // Zero-CDN, millimeter-accurate canvas, 18 built-in templates, QR & Barcode
  // =========================================================================

  const PAPER_SIZES = {
    A4: { id: 'A4', label: 'A4 (210 × 297 mm)', w: 210, h: 297, group: 'Standard Sheets' },
    A5: { id: 'A5', label: 'A5 (148 × 210 mm)', w: 148, h: 210, group: 'Standard Sheets' },
    A6: { id: 'A6', label: 'A6 (105 × 148 mm)', w: 105, h: 148, group: 'Standard Sheets' },
    Letter: { id: 'Letter', label: 'US Letter (215.9 × 279.4 mm)', w: 215.9, h: 279.4, group: 'Standard Sheets' },
    Legal: { id: 'Legal', label: 'US Legal (215.9 × 355.6 mm)', w: 215.9, h: 355.6, group: 'Standard Sheets' },
    '80mm': { id: '80mm', label: '80mm Thermal Roll (80 × 210 mm)', w: 80, h: 210, group: 'Thermal / PoS' },
    '58mm': { id: '58mm', label: '58mm Thermal Roll (58 × 190 mm)', w: 58, h: 190, group: 'Thermal / PoS' },
    '110mm': { id: '110mm', label: '110mm Wide Thermal (110 × 210 mm)', w: 110, h: 210, group: 'Thermal / PoS' },
    '100x150mm': { id: '100x150mm', label: '4×6" Shipping Label (100 × 150 mm)', w: 100, h: 150, group: 'Labels & Passes' },
    '180x80mm': { id: '180x80mm', label: 'Venue Ticket Stub (180 × 80 mm)', w: 180, h: 80, group: 'Labels & Passes' },
    custom: { id: 'custom', label: 'Custom Size (mm)', w: 210, h: 297, group: 'Custom' },
  };

  const DOC_TYPES = [
    { id: 'invoice', label: 'Invoice', shortLabel: 'Invoice', defaultPreset: 'inv_modern_a4', desc: 'Customer tax invoices & statements' },
    { id: 'pos_receipt', label: 'PoS Receipt', shortLabel: 'PoS Receipt', defaultPreset: 'pos_thermal_80', desc: 'Till receipts, restaurant & retail slips' },
    { id: 'quotation', label: 'Quotation', shortLabel: 'Quotation', defaultPreset: 'quo_executive_a4', desc: 'Wholesale quotes & price proposals' },
    { id: 'waybill', label: 'Waybill', shortLabel: 'Waybill', defaultPreset: 'wb_label_4x6', desc: 'Courier labels & dispatch manifests' },
    { id: 'payslip', label: 'Payslip', shortLabel: 'Payslip', defaultPreset: 'ps_corporate_a4', desc: 'Monthly employee payroll slips' },
    { id: 'ticket_pass', label: 'Event Pass', shortLabel: 'Event Pass', defaultPreset: 'tkt_stub_180x80', desc: 'Admission tickets & gate passes' },
  ];

  const FONT_FAMILIES = {
    sans: '-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Inter, Arial, sans-serif',
    serif: 'Georgia, "Times New Roman", Cambria, serif',
    mono: 'ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Courier New", monospace',
    condensed: '"Arial Narrow", "Roboto Condensed", -apple-system, BlinkMacSystemFont, sans-serif',
  };

  const MERGE_TAGS = [
    '{{company_name}}',
    '{{company_tagline}}',
    '{{company_email}}',
    '{{company_phone}}',
    '{{company_address}}',
    '{{company_tax_id}}',
    '{{doc_title}}',
    '{{doc_number}}',
    '{{status}}',
    '{{issue_date}}',
    '{{due_date}}',
    '{{customer_name}}',
    '{{served_by}}',
    '{{subtotal}}',
    '{{tax_amount}}',
    '{{total}}',
    '{{amount_paid}}',
    '{{payment_summary}}',
    '{{notes}}',
    '{{terms}}',
    '{{footer_note}}',
    '{{bank_details}}',
    '{{mpesa_details}}',
  ];

  const BLOCK_CATALOG = [
    { type: 'logo', label: 'Business Logo', category: 'Branding', defaultW: 24, defaultH: 24, desc: 'Uploaded company logo' },
    { type: 'company_info', label: 'Company Details', category: 'Branding', defaultW: 85, defaultH: 28, desc: 'Name, address, phone, email, tax ID' },
    { type: 'doc_header', label: 'Document Header', category: 'Document', defaultW: 72, defaultH: 26, desc: 'Title, number, status & dates' },
    { type: 'party_info', label: 'Customer / Party', category: 'Document', defaultW: 90, defaultH: 24, desc: 'Bill To, Recipient, Employee or Attendee' },
    { type: 'meta_grid', label: 'Metadata Box', category: 'Document', defaultW: 75, defaultH: 22, desc: 'Dates, ref, payment method, staff' },
    { type: 'items_table', label: 'Line Items Table', category: 'Financials', defaultW: 182, defaultH: 76, desc: 'Dynamic items, qty, unit price & totals' },
    { type: 'totals_box', label: 'Totals Summary', category: 'Financials', defaultW: 78, defaultH: 36, desc: 'Subtotal, discount, tax, grand total' },
    { type: 'payment_info', label: 'Payment Details', category: 'Financials', defaultW: 100, defaultH: 28, desc: 'Bank account, M-Pesa Paybill/Till' },
    { type: 'qr_code', label: 'QR Code', category: 'Scannable', defaultW: 26, defaultH: 26, desc: 'Real scannable SVG QR code' },
    { type: 'barcode', label: 'Barcode', category: 'Scannable', defaultW: 64, defaultH: 18, desc: 'Scannable Code-39 SVG barcode' },
    { type: 'text_block', label: 'Custom Text', category: 'Text & Shapes', defaultW: 120, defaultH: 16, desc: 'Rich text with {{merge_tags}}' },
    { type: 'signature', label: 'Signature / Stamp', category: 'Text & Shapes', defaultW: 68, defaultH: 24, desc: 'Authorized signature & company stamp' },
    { type: 'divider', label: 'Divider Line', category: 'Text & Shapes', defaultW: 182, defaultH: 4, desc: 'Solid, dashed or double rule' },
    { type: 'shape_box', label: 'Banner / Box', category: 'Text & Shapes', defaultW: 210, defaultH: 28, desc: 'Color strip, card or accent shape' },
    { type: 'badge_stamp', label: 'Status Stamp', category: 'Text & Shapes', defaultW: 40, defaultH: 14, desc: 'Bold badge or tilted PAID/COD stamp' },
  ];

  // =========================================================================
  // Zero-Dependency Pure-JS SVG QR Code Generator (Byte Mode, Versions 1-5, ECC-L)
  // =========================================================================

  const QR_GF_EXP = new Uint8Array(512);
  const QR_GF_LOG = new Uint8Array(256);
  (() => {
    let x = 1;
    for (let i = 0; i < 255; i++) {
      QR_GF_EXP[i] = x;
      QR_GF_LOG[x] = i;
      x <<= 1;
      if (x & 0x100) x ^= 0x11d;
    }
    for (let i = 255; i < 512; i++) QR_GF_EXP[i] = QR_GF_EXP[i - 255];
  })();

  function qrGfMul(a, b) {
    if (a === 0 || b === 0) return 0;
    return QR_GF_EXP[QR_GF_LOG[a] + QR_GF_LOG[b]];
  }

  function qrRsPoly(deg) {
    let poly = [1];
    for (let i = 0; i < deg; i++) {
      const next = new Array(poly.length + 1).fill(0);
      const factor = QR_GF_EXP[i];
      for (let j = 0; j < poly.length; j++) {
        next[j] ^= poly[j];
        next[j + 1] ^= qrGfMul(poly[j], factor);
      }
      poly = next;
    }
    return poly;
  }

  function qrRsEncode(data, ecLen) {
    const gen = qrRsPoly(ecLen);
    const res = new Uint8Array(data.length + ecLen);
    res.set(data);
    for (let i = 0; i < data.length; i++) {
      const coef = res[i];
      if (coef !== 0) {
        for (let j = 0; j < gen.length; j++) {
          res[i + j] ^= qrGfMul(gen[j], coef);
        }
      }
    }
    return Array.from(res.slice(data.length));
  }

  // Version specs for ECC-L single-block versions 1..5: [ver, size, dataCodewords, ecCodewords, alignCenter]
  const QR_SPECS = [
    { ver: 1, size: 21, dataCw: 19, ecCw: 7, align: [] },
    { ver: 2, size: 25, dataCw: 34, ecCw: 10, align: [6, 18] },
    { ver: 3, size: 29, dataCw: 55, ecCw: 15, align: [6, 22] },
    { ver: 4, size: 33, dataCw: 80, ecCw: 20, align: [6, 26] },
    { ver: 5, size: 37, dataCw: 108, ecCw: 26, align: [6, 30] },
  ];

  function generateQrSvg(rawText, fg = '#0b1b33', bg = '#ffffff') {
    const str = String(rawText || 'BIZZY').slice(0, 102);
    const bytes = [];
    for (let i = 0; i < str.length; i++) {
      const c = str.charCodeAt(i);
      if (c < 128) bytes.push(c);
      else bytes.push(63);
    }

    const spec = QR_SPECS.find((s) => bytes.length + 2 <= s.dataCw) || QR_SPECS[QR_SPECS.length - 1];
    const clipped = bytes.slice(0, spec.dataCw - 2);
    const bits = [];
    const pushBits = (val, len) => {
      for (let i = len - 1; i >= 0; i--) bits.push((val >>> i) & 1);
    };
    // Mode: Byte (0100), Length (8 bits)
    pushBits(0b0100, 4);
    pushBits(clipped.length, 8);
    clipped.forEach((b) => pushBits(b, 8));
    // Terminator + byte align
    const maxBits = spec.dataCw * 8;
    for (let i = 0; i < 4 && bits.length < maxBits; i++) bits.push(0);
    while (bits.length % 8 !== 0) bits.push(0);
    const codewords = [];
    for (let i = 0; i < bits.length; i += 8) {
      let byte = 0;
      for (let b = 0; b < 8; b++) byte = (byte << 1) | bits[i + b];
      codewords.push(byte);
    }
    const pads = [0xec, 0x11];
    let pIdx = 0;
    while (codewords.length < spec.dataCw) {
      codewords.push(pads[pIdx % 2]);
      pIdx++;
    }
    const ec = qrRsEncode(codewords, spec.ecCw);
    const allCw = codewords.concat(ec);

    const n = spec.size;
    const mat = Array.from({ length: n }, () => new Int8Array(n)); // 0 empty, 1 dark, -1 light
    const reserved = Array.from({ length: n }, () => new Uint8Array(n));

    const setMod = (r, c, dark, isRes = true) => {
      if (r < 0 || r >= n || c < 0 || c >= n) return;
      mat[r][c] = dark ? 1 : -1;
      if (isRes) reserved[r][c] = 1;
    };

    const drawFinder = (r0, c0) => {
      for (let dr = -1; dr <= 7; dr++) {
        for (let dc = -1; dc <= 7; dc++) {
          const r = r0 + dr;
          const c = c0 + dc;
          if (r < 0 || r >= n || c < 0 || c >= n) continue;
          const inBox = dr >= 0 && dr <= 6 && dc >= 0 && dc <= 6;
          const dark = inBox && (
            dr === 0 || dr === 6 || dc === 0 || dc === 6 || (dr >= 2 && dr <= 4 && dc >= 2 && dc <= 4)
          );
          setMod(r, c, dark, true);
        }
      }
    };

    drawFinder(0, 0);
    drawFinder(0, n - 7);
    drawFinder(n - 7, 0);

    // Alignment pattern for v2+
    if (spec.align.length === 2) {
      const ac = spec.align[1];
      for (let dr = -2; dr <= 2; dr++) {
        for (let dc = -2; dc <= 2; dc++) {
          const dark = Math.abs(dr) === 2 || Math.abs(dc) === 2 || (dr === 0 && dc === 0);
          setMod(ac + dr, ac + dc, dark, true);
        }
      }
    }

    // Timing patterns
    for (let i = 8; i < n - 8; i++) {
      if (!reserved[6][i]) setMod(6, i, i % 2 === 0, true);
      if (!reserved[i][6]) setMod(i, 6, i % 2 === 0, true);
    }

    // Reserve format areas + dark module
    for (let i = 0; i < 9; i++) {
      reserved[8][i] = 1;
      reserved[i][8] = 1;
    }
    for (let i = n - 8; i < n; i++) {
      reserved[8][i] = 1;
      reserved[i][8] = 1;
    }
    setMod(4 * spec.ver + 9, 8, true, true);

    // Place data bits (zigzag) with Mask 0: (r + c) % 2 === 0
    let bitIdx = 0;
    const totalBits = allCw.length * 8;
    for (let right = n - 1; right >= 1; right -= 2) {
      if (right === 6) right = 5;
      const upward = ((n - 1 - right) / 2) % 2 === 0;
      for (let step = 0; step < n; step++) {
        const r = upward ? n - 1 - step : step;
        for (let colOff = 0; colOff < 2; colOff++) {
          const c = right - colOff;
          if (reserved[r][c]) continue;
          let bit = 0;
          if (bitIdx < totalBits) {
            const cw = allCw[bitIdx >> 3];
            bit = (cw >>> (7 - (bitIdx & 7))) & 1;
            bitIdx++;
          }
          if ((r + c) % 2 === 0) bit ^= 1; // Mask 0
          mat[r][c] = bit ? 1 : -1;
        }
      }
    }

    // Format info for ECC-L (01) + Mask 0 (000) -> 15-bit BCH + XOR mask = 0x77c4
    const fmt = 0x77c4;
    const fmtBit = (i) => ((fmt >>> i) & 1) === 1;
    const fCoords1 = [
      [8, 0], [8, 1], [8, 2], [8, 3], [8, 4], [8, 5], [8, 7], [8, 8],
      [7, 8], [5, 8], [4, 8], [3, 8], [2, 8], [1, 8], [0, 8],
    ];
    for (let i = 0; i < 15; i++) {
      const dark = fmtBit(14 - i);
      const [r1, c1] = fCoords1[i];
      mat[r1][c1] = dark ? 1 : -1;
      if (i < 8) mat[n - 1 - i][8] = dark ? 1 : -1;
      else mat[8][n - 15 + i] = dark ? 1 : -1;
    }

    const qz = 2;
    const vb = n + qz * 2;
    let rects = '';
    for (let r = 0; r < n; r++) {
      for (let c = 0; c < n; c++) {
        if (mat[r][c] === 1) {
          rects += `<rect x="${c + qz}" y="${r + qz}" width="1" height="1"/>`;
        }
      }
    }
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${vb} ${vb}" width="100%" height="100%" shape-rendering="crispEdges"><rect width="${vb}" height="${vb}" fill="${bg}"/><g fill="${fg}">${rects}</g></svg>`;
  }

  // =========================================================================
  // Zero-Dependency Code-39 SVG Barcode Generator
  // =========================================================================

  const CODE39 = {
    '0': 'nnnwwnwnn', '1': 'wnnwnnnnw', '2': 'nnwwnnnnw', '3': 'wnwwnnnnn',
    '4': 'nnnwwnnnw', '5': 'wnnwwnnnn', '6': 'nnwwwnnnn', '7': 'nnnwnnwnw',
    '8': 'wnnwnnwnn', '9': 'nnwwnnwnn', 'A': 'wnnnnwnnw', 'B': 'nnwnnwnnw',
    'C': 'wnwnnwnnn', 'D': 'nnnnwwnnw', 'E': 'wnnnwwnnn', 'F': 'nnwnwwnnn',
    'G': 'nnnnnwwnw', 'H': 'wnnnnwwnn', 'I': 'nnwnnwwnn', 'J': 'nnnnwwwnn',
    'K': 'wnnnnnnww', 'L': 'nnwnnnnww', 'M': 'wnwnnnnwn', 'N': 'nnnnwnnww',
    'O': 'wnnnwnnwn', 'P': 'nnwnwnnwn', 'Q': 'nnnnnnwww', 'R': 'wnnnnnwwn',
    'S': 'nnwnnnwwn', 'T': 'nnnnwnwwn', 'U': 'wwnnnnnnw', 'V': 'nwwnnnnnw',
    'W': 'wwwnnnnnn', 'X': 'nwnnwnnnw', 'Y': 'wwnnwnnnn', 'Z': 'nwwnwnnnn',
    '-': 'nwnnnnwnw', '.': 'wwnnnnwnn', ' ': 'nwwnnnwnn', '$': 'nwnwnwnnn',
    '/': 'nwnwnnnwn', '+': 'nwnnnwnwn', '%': 'nnnwnwnwn', '*': 'nwnnwnwnn',
  };

  function generateBarcodeSvg(rawCode, fg = '#0b1b33', showText = true) {
    const clean = String(rawCode || 'BIZZY-0001')
      .toUpperCase()
      .replace(/[^0-9A-Z\-. $/+%]/g, '')
      .slice(0, 26) || 'BIZZY';
    const encoded = `*${clean}*`;
    let x = 6;
    const bars = [];
    for (let i = 0; i < encoded.length; i++) {
      const pat = CODE39[encoded[i]] || CODE39['-'];
      for (let j = 0; j < pat.length; j++) {
        const w = pat[j] === 'w' ? 3 : 1;
        if (j % 2 === 0) bars.push(`<rect x="${x}" y="0" width="${w}" height="38"/>`);
        x += w;
      }
      x += 1; // inter-character gap
    }
    const totalW = x + 6;
    const totalH = showText ? 52 : 38;
    const textEl = showText
      ? `<text x="${totalW / 2}" y="49" text-anchor="middle" font-family="ui-monospace, monospace" font-size="10" font-weight="700" fill="${fg}" letter-spacing="1.2">${clean.replace(/&/g, '&amp;').replace(/</g, '&lt;')}</text>`
      : '';
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${totalW} ${totalH}" width="100%" height="100%" preserveAspectRatio="xMidYMid meet" shape-rendering="crispEdges"><g fill="${fg}">${bars.join('')}</g>${textEl}</svg>`;
  }

  // =========================================================================
  // 18 Hand-Crafted Built-in Templates (Across All 6 Document Types & Sizes)
  // =========================================================================

  function makeEl(id, type, label, x, y, w, h, style = {}, props = {}, extra = {}) {
    return {
      id,
      type,
      label,
      x,
      y,
      w,
      h,
      zIndex: extra.zIndex ?? 10,
      locked: Boolean(extra.locked),
      visible: extra.visible !== false,
      rotate: extra.rotate || 0,
      style: {
        fontSize: 9.5,
        fontWeight: '400',
        fontFamily: 'inherit',
        color: '#0f172a',
        bgColor: 'transparent',
        borderColor: '#cbd5e1',
        borderWidth: 0,
        borderStyle: 'solid',
        borderRadius: 0,
        padding: 0,
        textAlign: 'left',
        opacity: 1,
        ...style,
      },
      props: { ...props },
    };
  }

  const BUILTIN_PRESETS = [
    // ── INVOICE 1: Modern Executive A4 ──
    {
      preset_key: 'inv_modern_a4',
      doc_type: 'invoice',
      name: 'Modern Executive (A4)',
      description: 'Clean blue top bar, logo + brand left, bold invoice badge right, shaded table & QR verification.',
      paper_size: 'A4',
      width_mm: 210,
      height_mm: 297,
      orientation: 'portrait',
      layout: {
        margins: { top: 14, right: 14, bottom: 14, left: 14 },
        bgColor: '#ffffff',
        accentColor: '#0284c7',
        secondaryColor: '#0f172a',
        fontFamily: 'sans',
        baseFontSize: 9.5,
        pageBorder: false,
        pageBorderColor: '#cbd5e1',
        watermark: { enabled: false, text: 'PAID', opacity: 0.08, angle: -32, autoStatus: true },
        elements: [
          makeEl('bg_top', 'shape_box', 'Top Accent Strip', 0, 0, 210, 8, { bgColor: '#0284c7' }, {}, { zIndex: 1 }),
          makeEl('logo', 'logo', 'Business Logo', 14, 15, 22, 22, { borderRadius: 11 }, { shape: 'circle', fit: 'cover' }, { zIndex: 5 }),
          makeEl('company', 'company_info', 'Company Details', 40, 15, 92, 28, { fontSize: 9 }, { showName: true, showTagline: true, showAddress: true, showEmail: true, showPhone: true, showTaxId: true, showWebsite: false }, { zIndex: 6 }),
          makeEl('header', 'doc_header', 'Invoice Title & No.', 134, 15, 62, 28, { textAlign: 'right', color: '#0284c7', fontSize: 18, fontWeight: '800' }, { title: 'INVOICE', showNumber: true, showStatus: true, showDates: false }, { zIndex: 7 }),
          makeEl('div1', 'divider', 'Header Divider', 14, 46, 182, 3, { borderColor: '#e2e8f0', borderWidth: 1, borderStyle: 'solid' }, {}, { zIndex: 8 }),
          makeEl('party', 'party_info', 'Bill To', 14, 52, 95, 24, { fontSize: 9.5 }, { heading: 'BILL TO', showPhone: true, showAddress: true }, { zIndex: 9 }),
          makeEl('meta', 'meta_grid', 'Invoice Dates & Terms', 120, 52, 76, 24, { fontSize: 9, textAlign: 'right', bgColor: '#f8fafc', borderColor: '#e2e8f0', borderWidth: 1, borderRadius: 2, padding: 3 }, { showIssueDate: true, showDueDate: true, showPaidDate: true, showReference: false }, { zIndex: 10 }),
          makeEl('table', 'items_table', 'Line Items Table', 14, 82, 182, 92, { fontSize: 9, tableHeaderBg: '#0284c7', tableHeaderColor: '#ffffff', tableStriped: true, tableStyle: 'modern', borderColor: '#e2e8f0' }, { showQty: true, showUnit: true, showTotal: true, showVariant: true }, { zIndex: 11 }),
          makeEl('payment', 'payment_info', 'Payment Instructions', 14, 180, 96, 38, { fontSize: 8.5, bgColor: '#f8fafc', borderColor: '#e2e8f0', borderWidth: 1, borderRadius: 2, padding: 3.5 }, { heading: 'PAYMENT INSTRUCTIONS', showBank: true, showMpesa: true, showSummary: true }, { zIndex: 12 }),
          makeEl('totals', 'totals_box', 'Totals Box', 118, 180, 78, 38, { fontSize: 9.5, bgColor: '#ffffff', borderColor: '#cbd5e1', borderWidth: 1, borderRadius: 2, padding: 3, grandBg: '#0284c7', grandColor: '#ffffff' }, { showSubtotal: true, showDiscount: true, showTax: true, showPaid: true, grandLabel: 'TOTAL DUE' }, { zIndex: 13 }),
          makeEl('notes', 'text_block', 'Terms & Notes', 14, 224, 146, 22, { fontSize: 8.5, color: '#475569' }, { text: 'Notes: {{notes}}\n{{terms}}' }, { zIndex: 14 }),
          makeEl('qr', 'qr_code', 'Verification QR', 168, 224, 28, 28, { color: '#0f172a', bgColor: '#ffffff' }, { value: '{{company_name}}|{{doc_number}}|{{total}}', caption: 'Scan to verify' }, { zIndex: 15 }),
          makeEl('sig', 'signature', 'Authorized Signature', 14, 254, 72, 26, { fontSize: 8.5, color: '#334155' }, { label: 'Authorized Signature', showImage: true, showDateLine: true }, { zIndex: 16 }),
          makeEl('footer', 'text_block', 'Footer Line', 14, 283, 182, 8, { fontSize: 8, textAlign: 'center', color: '#64748b' }, { text: '{{company_name}} · {{company_email}} · {{company_phone}}' }, { zIndex: 17 }),
        ],
      },
    },

    // ── INVOICE 2: Corporate Classic A4 ──
    {
      preset_key: 'inv_classic_a4',
      doc_type: 'invoice',
      name: 'Corporate Classic (A4)',
      description: 'Formal serif typography, double divider rules, framed page border, classic accounting feel.',
      paper_size: 'A4',
      width_mm: 210,
      height_mm: 297,
      orientation: 'portrait',
      layout: {
        margins: { top: 16, right: 16, bottom: 16, left: 16 },
        bgColor: '#ffffff',
        accentColor: '#1e293b',
        secondaryColor: '#334155',
        fontFamily: 'serif',
        baseFontSize: 9.5,
        pageBorder: true,
        pageBorderColor: '#94a3b8',
        watermark: { enabled: false, text: 'ORIGINAL', opacity: 0.06, angle: -30, autoStatus: false },
        elements: [
          makeEl('logo', 'logo', 'Company Crest', 16, 16, 20, 20, { borderRadius: 2 }, { shape: 'rounded', fit: 'contain' }, { zIndex: 5 }),
          makeEl('company', 'company_info', 'Company Header', 40, 16, 95, 26, { fontSize: 9.5 }, { showName: true, showTagline: true, showAddress: true, showEmail: true, showPhone: true, showTaxId: true }, { zIndex: 6 }),
          makeEl('header', 'doc_header', 'Document Title', 136, 16, 58, 26, { textAlign: 'right', color: '#0f172a', fontSize: 19, fontWeight: '700' }, { title: 'TAX INVOICE', showNumber: true, showStatus: true, showDates: false }, { zIndex: 7 }),
          makeEl('div1', 'divider', 'Double Rule', 16, 46, 178, 4, { borderColor: '#1e293b', borderWidth: 2, borderStyle: 'double' }, {}, { zIndex: 8 }),
          makeEl('party', 'party_info', 'Billed Client', 16, 54, 90, 25, { fontSize: 9.5, borderColor: '#cbd5e1', borderWidth: 1, padding: 3 }, { heading: 'INVOICE TO', showPhone: true, showAddress: true }, { zIndex: 9 }),
          makeEl('meta', 'meta_grid', 'Reference & Dates', 112, 54, 82, 25, { fontSize: 9, borderColor: '#cbd5e1', borderWidth: 1, padding: 3 }, { showIssueDate: true, showDueDate: true, showPaidDate: true }, { zIndex: 10 }),
          makeEl('table', 'items_table', 'Statement Table', 16, 86, 178, 96, { fontSize: 9, tableHeaderBg: '#1e293b', tableHeaderColor: '#ffffff', tableStriped: false, tableStyle: 'grid', borderColor: '#94a3b8' }, { showQty: true, showUnit: true, showTotal: true }, { zIndex: 11 }),
          makeEl('payment', 'payment_info', 'Remittance Details', 16, 188, 94, 36, { fontSize: 8.5, borderColor: '#cbd5e1', borderWidth: 1, padding: 3 }, { heading: 'BANK & PAYMENT DETAILS', showBank: true, showMpesa: true }, { zIndex: 12 }),
          makeEl('totals', 'totals_box', 'Account Totals', 116, 188, 78, 36, { fontSize: 9.5, borderColor: '#1e293b', borderWidth: 1, padding: 3, grandBg: '#1e293b', grandColor: '#ffffff' }, { showSubtotal: true, showDiscount: true, showTax: true, grandLabel: 'BALANCE DUE' }, { zIndex: 13 }),
          makeEl('notes', 'text_block', 'Terms of Trade', 16, 230, 178, 18, { fontSize: 8.5, color: '#334155' }, { text: 'Terms: {{terms}}\n{{notes}}' }, { zIndex: 14 }),
          makeEl('sig', 'signature', 'Company Sign-Off', 16, 253, 75, 25, { fontSize: 8.5 }, { label: 'For {{company_name}}', showImage: true, showDateLine: true }, { zIndex: 15 }),
          makeEl('barcode', 'barcode', 'Document Barcode', 124, 257, 70, 18, { color: '#0f172a' }, { value: '{{doc_number}}', showText: true }, { zIndex: 16 }),
        ],
      },
    },

    // ── INVOICE 3: Minimalist Swiss A4 ──
    {
      preset_key: 'inv_swiss_a4',
      doc_type: 'invoice',
      name: 'Minimalist Swiss (A4)',
      description: 'Ultra-clean editorial grid, generous whitespace, hairline dividers, modern monochrome.',
      paper_size: 'A4',
      width_mm: 210,
      height_mm: 297,
      orientation: 'portrait',
      layout: {
        margins: { top: 18, right: 18, bottom: 18, left: 18 },
        bgColor: '#ffffff',
        accentColor: '#0f172a',
        secondaryColor: '#64748b',
        fontFamily: 'sans',
        baseFontSize: 9,
        pageBorder: false,
        watermark: { enabled: false, text: 'DRAFT', opacity: 0.06, angle: -30, autoStatus: false },
        elements: [
          makeEl('header', 'doc_header', 'Title Block', 18, 18, 86, 24, { color: '#0f172a', fontSize: 24, fontWeight: '800', letterSpacing: '0.06em' }, { title: 'INVOICE', showNumber: true, showStatus: false }, { zIndex: 5 }),
          makeEl('logo', 'logo', 'Mark', 172, 18, 20, 20, { borderRadius: 4 }, { shape: 'rounded', fit: 'contain' }, { zIndex: 6 }),
          makeEl('div1', 'divider', 'Hairline', 18, 45, 174, 2, { borderColor: '#0f172a', borderWidth: 1.5, borderStyle: 'solid' }, {}, { zIndex: 7 }),
          makeEl('company', 'company_info', 'From', 18, 52, 60, 28, { fontSize: 8.5, color: '#334155' }, { showName: true, showAddress: true, showEmail: true, showPhone: true, showTaxId: true }, { zIndex: 8 }),
          makeEl('party', 'party_info', 'To', 84, 52, 58, 28, { fontSize: 8.5 }, { heading: 'CLIENT', showPhone: true, showAddress: true }, { zIndex: 9 }),
          makeEl('meta', 'meta_grid', 'Dates', 146, 52, 46, 28, { fontSize: 8.5, textAlign: 'right' }, { showIssueDate: true, showDueDate: true, showPaidDate: true }, { zIndex: 10 }),
          makeEl('table', 'items_table', 'Items', 18, 88, 174, 96, { fontSize: 9, tableHeaderBg: 'transparent', tableHeaderColor: '#0f172a', tableStriped: false, tableStyle: 'minimal', borderColor: '#cbd5e1' }, { showQty: true, showUnit: true, showTotal: true }, { zIndex: 11 }),
          makeEl('totals', 'totals_box', 'Totals', 118, 190, 74, 34, { fontSize: 9.5, grandBg: '#0f172a', grandColor: '#ffffff', padding: 2 }, { showSubtotal: true, showDiscount: true, showTax: true, grandLabel: 'TOTAL' }, { zIndex: 12 }),
          makeEl('payment', 'payment_info', 'Payment', 18, 190, 92, 34, { fontSize: 8.5, color: '#475569' }, { heading: 'PAYMENT', showBank: true, showMpesa: true }, { zIndex: 13 }),
          makeEl('notes', 'text_block', 'Footer Note', 18, 256, 174, 18, { fontSize: 8, color: '#64748b' }, { text: '{{notes}}\n{{terms}}' }, { zIndex: 14 }),
        ],
      },
    },

    // ── INVOICE 4: Bold Color Band A4 ──
    {
      preset_key: 'inv_bold_a4',
      doc_type: 'invoice',
      name: 'Bold Color Band (A4)',
      description: 'High-impact deep navy header banner with white brand typography and vibrant accent highlights.',
      paper_size: 'A4',
      width_mm: 210,
      height_mm: 297,
      orientation: 'portrait',
      layout: {
        margins: { top: 14, right: 14, bottom: 14, left: 14 },
        bgColor: '#ffffff',
        accentColor: '#1d4ed8',
        secondaryColor: '#06b6d4',
        fontFamily: 'sans',
        baseFontSize: 9.5,
        pageBorder: false,
        watermark: { enabled: false, text: 'PAID', opacity: 0.08, angle: -30, autoStatus: true },
        elements: [
          makeEl('banner', 'shape_box', 'Hero Header Banner', 0, 0, 210, 44, { bgColor: '#0f172a' }, {}, { zIndex: 1 }),
          makeEl('accent_bar', 'shape_box', 'Cyan Accent Line', 0, 44, 210, 3, { bgColor: '#06b6d4' }, {}, { zIndex: 2 }),
          makeEl('logo', 'logo', 'Brand Logo', 14, 10, 24, 24, { borderRadius: 12, bgColor: '#ffffff', padding: 1 }, { shape: 'circle', fit: 'cover' }, { zIndex: 5 }),
          makeEl('company', 'company_info', 'Company (White)', 42, 9, 94, 28, { color: '#f8fafc', fontSize: 8.8 }, { showName: true, showTagline: true, showEmail: true, showPhone: true, showTaxId: true }, { zIndex: 6 }),
          makeEl('header', 'doc_header', 'Invoice Hero Title', 138, 10, 58, 28, { textAlign: 'right', color: '#22d3ee', fontSize: 20, fontWeight: '800' }, { title: 'INVOICE', showNumber: true, showStatus: true, lightNumber: true }, { zIndex: 7 }),
          makeEl('party', 'party_info', 'Customer Box', 14, 54, 96, 25, { bgColor: '#f1f5f9', borderRadius: 2.5, padding: 3.5, fontSize: 9.2 }, { heading: 'BILLED TO', showPhone: true, showAddress: true }, { zIndex: 8 }),
          makeEl('meta', 'meta_grid', 'Dates Card', 116, 54, 80, 25, { bgColor: '#f1f5f9', borderRadius: 2.5, padding: 3.5, fontSize: 9 }, { showIssueDate: true, showDueDate: true, showPaidDate: true }, { zIndex: 9 }),
          makeEl('table', 'items_table', 'Line Items', 14, 86, 182, 92, { fontSize: 9, tableHeaderBg: '#0f172a', tableHeaderColor: '#ffffff', tableStriped: true, tableStyle: 'modern', borderColor: '#e2e8f0' }, { showQty: true, showUnit: true, showTotal: true }, { zIndex: 10 }),
          makeEl('payment', 'payment_info', 'Payment Card', 14, 184, 96, 36, { bgColor: '#f8fafc', borderColor: '#06b6d4', borderWidth: 1, borderRadius: 2.5, padding: 3.5, fontSize: 8.5 }, { heading: 'HOW TO PAY', showBank: true, showMpesa: true }, { zIndex: 11 }),
          makeEl('totals', 'totals_box', 'Summary Box', 118, 184, 78, 36, { fontSize: 9.5, grandBg: '#1d4ed8', grandColor: '#ffffff', borderRadius: 2.5, padding: 3, bgColor: '#f8fafc', borderColor: '#cbd5e1', borderWidth: 1 }, { showSubtotal: true, showDiscount: true, showTax: true, grandLabel: 'AMOUNT DUE' }, { zIndex: 12 }),
          makeEl('qr', 'qr_code', 'QR Verify', 168, 228, 28, 28, { color: '#0f172a' }, { value: '{{company_name}}|{{doc_number}}|{{total}}', caption: 'Verify' }, { zIndex: 13 }),
          makeEl('notes', 'text_block', 'Terms & Thanks', 14, 228, 146, 26, { fontSize: 8.5, color: '#475569' }, { text: '{{notes}}\n{{terms}}' }, { zIndex: 14 }),
          makeEl('footer_bar', 'shape_box', 'Bottom Strip', 0, 289, 210, 8, { bgColor: '#0f172a' }, {}, { zIndex: 2 }),
        ],
      },
    },

    // ── INVOICE 5: Compact Half-Page A5 ──
    {
      preset_key: 'inv_compact_a5',
      doc_type: 'invoice',
      name: 'Compact Half-Page (A5)',
      description: 'Space-efficient A5 invoice layout ideal for field billing, delivery notes & 2-up printing.',
      paper_size: 'A5',
      width_mm: 148,
      height_mm: 210,
      orientation: 'portrait',
      layout: {
        margins: { top: 10, right: 10, bottom: 10, left: 10 },
        bgColor: '#ffffff',
        accentColor: '#0284c7',
        secondaryColor: '#0f172a',
        fontFamily: 'sans',
        baseFontSize: 8.5,
        pageBorder: false,
        watermark: { enabled: false, text: 'PAID', opacity: 0.08, angle: -30, autoStatus: false },
        elements: [
          makeEl('logo', 'logo', 'Logo', 10, 10, 16, 16, { borderRadius: 8 }, { shape: 'circle', fit: 'cover' }, { zIndex: 5 }),
          makeEl('company', 'company_info', 'Company', 29, 10, 62, 20, { fontSize: 8 }, { showName: true, showAddress: true, showPhone: true, showTaxId: true }, { zIndex: 6 }),
          makeEl('header', 'doc_header', 'Invoice Header', 93, 10, 45, 20, { textAlign: 'right', color: '#0284c7', fontSize: 14, fontWeight: '800' }, { title: 'INVOICE', showNumber: true, showStatus: true }, { zIndex: 7 }),
          makeEl('div1', 'divider', 'Rule', 10, 33, 128, 2, { borderColor: '#0284c7', borderWidth: 1.5, borderStyle: 'solid' }, {}, { zIndex: 8 }),
          makeEl('party', 'party_info', 'Bill To', 10, 38, 68, 18, { fontSize: 8.5 }, { heading: 'BILL TO', showPhone: true }, { zIndex: 9 }),
          makeEl('meta', 'meta_grid', 'Dates', 82, 38, 56, 18, { fontSize: 8, textAlign: 'right' }, { showIssueDate: true, showDueDate: true }, { zIndex: 10 }),
          makeEl('table', 'items_table', 'Items', 10, 60, 128, 72, { fontSize: 8, tableHeaderBg: '#0284c7', tableHeaderColor: '#ffffff', tableStriped: true, tableStyle: 'modern', tableCompact: true }, { showQty: true, showUnit: true, showTotal: true }, { zIndex: 11 }),
          makeEl('payment', 'payment_info', 'Pay Info', 10, 136, 62, 28, { fontSize: 7.5, bgColor: '#f8fafc', padding: 2.5, borderRadius: 2 }, { heading: 'PAYMENT', showBank: true, showMpesa: true }, { zIndex: 12 }),
          makeEl('totals', 'totals_box', 'Totals', 76, 136, 62, 28, { fontSize: 8.5, grandBg: '#0284c7', grandColor: '#ffffff', padding: 2 }, { showSubtotal: true, showDiscount: true, showTax: true, grandLabel: 'TOTAL' }, { zIndex: 13 }),
          makeEl('notes', 'text_block', 'Notes', 10, 170, 96, 20, { fontSize: 7.5, color: '#475569' }, { text: '{{notes}}\n{{terms}}' }, { zIndex: 14 }),
          makeEl('qr', 'qr_code', 'QR', 114, 170, 24, 24, { color: '#0f172a' }, { value: '{{doc_number}}|{{total}}' }, { zIndex: 15 }),
        ],
      },
    },

    // ── INVOICE 6: Thermal Tax Invoice 80mm ──
    {
      preset_key: 'inv_thermal_80',
      doc_type: 'invoice',
      name: 'Thermal Tax Invoice (80mm)',
      description: 'Print customer tax invoices directly onto an 80mm thermal roll printer with VAT & QR code.',
      paper_size: '80mm',
      width_mm: 80,
      height_mm: 215,
      orientation: 'portrait',
      layout: {
        margins: { top: 4, right: 4, bottom: 6, left: 4 },
        bgColor: '#ffffff',
        accentColor: '#0f172a',
        secondaryColor: '#334155',
        fontFamily: 'mono',
        baseFontSize: 8,
        pageBorder: false,
        watermark: { enabled: false, text: '', opacity: 0.08, angle: -30, autoStatus: false },
        elements: [
          makeEl('logo', 'logo', 'Logo', 32, 4, 16, 16, { borderRadius: 8 }, { shape: 'circle', fit: 'cover' }, { zIndex: 5 }),
          makeEl('company', 'company_info', 'Business Info', 4, 22, 72, 22, { textAlign: 'center', fontSize: 7.5 }, { showName: true, showAddress: true, showPhone: true, showTaxId: true }, { zIndex: 6 }),
          makeEl('div1', 'divider', 'Dashed Rule', 4, 46, 72, 2, { borderColor: '#0f172a', borderWidth: 1, borderStyle: 'dashed' }, {}, { zIndex: 7 }),
          makeEl('header', 'doc_header', 'Tax Invoice Title', 4, 49, 72, 16, { textAlign: 'center', fontSize: 11, fontWeight: '800', color: '#0f172a' }, { title: 'TAX INVOICE', showNumber: true, showStatus: true }, { zIndex: 8 }),
          makeEl('party', 'party_info', 'Customer', 4, 67, 72, 14, { fontSize: 7.8 }, { heading: 'BILL TO', showPhone: true }, { zIndex: 9 }),
          makeEl('meta', 'meta_grid', 'Dates', 4, 82, 72, 13, { fontSize: 7.5 }, { showIssueDate: true, showDueDate: true }, { zIndex: 10 }),
          makeEl('div2', 'divider', 'Rule', 4, 96, 72, 2, { borderColor: '#0f172a', borderWidth: 1, borderStyle: 'dashed' }, {}, { zIndex: 11 }),
          makeEl('table', 'items_table', 'Thermal Items', 4, 99, 72, 42, { fontSize: 7.5, tableHeaderBg: 'transparent', tableHeaderColor: '#0f172a', tableStyle: 'thermal', tableCompact: true }, { showQty: true, showUnit: false, showTotal: true }, { zIndex: 12 }),
          makeEl('totals', 'totals_box', 'Totals', 4, 144, 72, 26, { fontSize: 8, grandBg: '#0f172a', grandColor: '#ffffff', padding: 1.5 }, { showSubtotal: true, showDiscount: true, showTax: true, grandLabel: 'TOTAL DUE' }, { zIndex: 13 }),
          makeEl('qr', 'qr_code', 'Fiscal QR', 28, 174, 24, 24, { color: '#0f172a' }, { value: '{{company_name}}|{{doc_number}}|{{total}}' }, { zIndex: 14 }),
          makeEl('footer', 'text_block', 'Footer', 4, 200, 72, 10, { fontSize: 7, textAlign: 'center', color: '#334155' }, { text: '{{footer_note}}' }, { zIndex: 15 }),
        ],
      },
    },

    // ── POS RECEIPT 1: Thermal Classic 80mm ──
    {
      preset_key: 'pos_thermal_80',
      doc_type: 'pos_receipt',
      name: 'Thermal Classic (80mm)',
      description: 'Crisp standard 80mm till receipt with centered logo, dashed dividers, monospace items & barcode.',
      paper_size: '80mm',
      width_mm: 80,
      height_mm: 205,
      orientation: 'portrait',
      layout: {
        margins: { top: 4, right: 4, bottom: 6, left: 4 },
        bgColor: '#ffffff',
        accentColor: '#0f172a',
        secondaryColor: '#475569',
        fontFamily: 'mono',
        baseFontSize: 8,
        pageBorder: false,
        watermark: { enabled: false, text: '', opacity: 0.08, angle: -30, autoStatus: false },
        elements: [
          makeEl('logo', 'logo', 'Store Logo', 32, 4, 16, 16, { borderRadius: 8 }, { shape: 'circle', fit: 'cover' }, { zIndex: 5 }),
          makeEl('company', 'company_info', 'Store Header', 4, 22, 72, 22, { textAlign: 'center', fontSize: 7.8 }, { showName: true, showAddress: true, showPhone: true, showTaxId: true }, { zIndex: 6 }),
          makeEl('div1', 'divider', 'Top Dash', 4, 45, 72, 2, { borderColor: '#0f172a', borderWidth: 1, borderStyle: 'dashed' }, {}, { zIndex: 7 }),
          makeEl('header', 'doc_header', 'Receipt Header', 4, 48, 72, 14, { textAlign: 'center', fontSize: 10.5, fontWeight: '800', color: '#0f172a' }, { title: 'SALES RECEIPT', showNumber: true, showStatus: false }, { zIndex: 8 }),
          makeEl('meta', 'meta_grid', 'Cashier & Customer', 4, 63, 72, 16, { fontSize: 7.5 }, { showIssueDate: true, showCustomer: true, showServedBy: true }, { zIndex: 9 }),
          makeEl('div2', 'divider', 'Items Dash', 4, 80, 72, 2, { borderColor: '#0f172a', borderWidth: 1, borderStyle: 'dashed' }, {}, { zIndex: 10 }),
          makeEl('table', 'items_table', 'Receipt Items', 4, 83, 72, 48, { fontSize: 7.6, tableStyle: 'thermal', tableCompact: true, tableHeaderBg: 'transparent', tableHeaderColor: '#0f172a' }, { showQty: true, showUnit: false, showTotal: true, showVariant: true }, { zIndex: 11 }),
          makeEl('div3', 'divider', 'Totals Dash', 4, 132, 72, 2, { borderColor: '#0f172a', borderWidth: 1, borderStyle: 'dashed' }, {}, { zIndex: 12 }),
          makeEl('totals', 'totals_box', 'Receipt Totals', 4, 135, 72, 28, { fontSize: 8.2, grandBg: '#0f172a', grandColor: '#ffffff', padding: 1.5 }, { showSubtotal: true, showDiscount: true, showTax: false, showPaid: true, grandLabel: 'TOTAL' }, { zIndex: 13 }),
          makeEl('barcode', 'barcode', 'Receipt Barcode', 10, 166, 60, 16, { color: '#0f172a' }, { value: '{{doc_number}}', showText: true }, { zIndex: 14 }),
          makeEl('footer', 'text_block', 'Thank You Footer', 4, 185, 72, 14, { fontSize: 7.2, textAlign: 'center', color: '#334155' }, { text: '{{footer_note}}' }, { zIndex: 15 }),
        ],
      },
    },

    // ── POS RECEIPT 2: Compact Mini Thermal 58mm ──
    {
      preset_key: 'pos_thermal_58',
      doc_type: 'pos_receipt',
      name: 'Compact Mini Thermal (58mm)',
      description: 'Tailored for 58mm Bluetooth & handheld mobile thermal printers with ultra-tight margins.',
      paper_size: '58mm',
      width_mm: 58,
      height_mm: 185,
      orientation: 'portrait',
      layout: {
        margins: { top: 3, right: 3, bottom: 5, left: 3 },
        bgColor: '#ffffff',
        accentColor: '#0f172a',
        secondaryColor: '#334155',
        fontFamily: 'mono',
        baseFontSize: 7,
        pageBorder: false,
        watermark: { enabled: false, text: '', opacity: 0.08, angle: -30, autoStatus: false },
        elements: [
          makeEl('company', 'company_info', 'Shop Name', 3, 3, 52, 20, { textAlign: 'center', fontSize: 7 }, { showName: true, showPhone: true, showAddress: true }, { zIndex: 5 }),
          makeEl('div1', 'divider', 'Dash', 3, 24, 52, 2, { borderColor: '#0f172a', borderWidth: 1, borderStyle: 'dashed' }, {}, { zIndex: 6 }),
          makeEl('header', 'doc_header', 'Receipt No.', 3, 27, 52, 12, { textAlign: 'center', fontSize: 9, fontWeight: '800' }, { title: 'RECEIPT', showNumber: true, showStatus: false }, { zIndex: 7 }),
          makeEl('meta', 'meta_grid', 'Date & Client', 3, 40, 52, 14, { fontSize: 6.8 }, { showIssueDate: true, showCustomer: true }, { zIndex: 8 }),
          makeEl('div2', 'divider', 'Dash 2', 3, 55, 52, 2, { borderColor: '#0f172a', borderWidth: 1, borderStyle: 'dashed' }, {}, { zIndex: 9 }),
          makeEl('table', 'items_table', 'Items', 3, 58, 52, 52, { fontSize: 6.8, tableStyle: 'thermal', tableCompact: true }, { showQty: true, showUnit: false, showTotal: true }, { zIndex: 10 }),
          makeEl('totals', 'totals_box', 'Totals', 3, 113, 52, 26, { fontSize: 7.2, grandBg: '#0f172a', grandColor: '#ffffff', padding: 1.5 }, { showSubtotal: true, showDiscount: true, showPaid: true, grandLabel: 'TOTAL' }, { zIndex: 11 }),
          makeEl('qr', 'qr_code', 'QR', 18, 143, 22, 22, { color: '#0f172a' }, { value: '{{doc_number}}|{{total}}' }, { zIndex: 12 }),
          makeEl('footer', 'text_block', 'Footer', 3, 168, 52, 12, { fontSize: 6.5, textAlign: 'center' }, { text: 'Thank you!\n{{company_name}}' }, { zIndex: 13 }),
        ],
      },
    },

    // ── POS RECEIPT 3: Modern Thermal + QR 80mm ──
    {
      preset_key: 'pos_modern_qr_80',
      doc_type: 'pos_receipt',
      name: 'Modern Thermal + QR (80mm)',
      description: 'Sleek dark top header badge, clean sans-serif items, M-Pesa/Till info & scannable QR code.',
      paper_size: '80mm',
      width_mm: 80,
      height_mm: 220,
      orientation: 'portrait',
      layout: {
        margins: { top: 4, right: 4, bottom: 5, left: 4 },
        bgColor: '#ffffff',
        accentColor: '#0284c7',
        secondaryColor: '#0f172a',
        fontFamily: 'sans',
        baseFontSize: 8,
        pageBorder: false,
        watermark: { enabled: false, text: '', opacity: 0.08, angle: -30, autoStatus: false },
        elements: [
          makeEl('top_box', 'shape_box', 'Dark Top Header', 0, 0, 80, 24, { bgColor: '#0f172a' }, {}, { zIndex: 1 }),
          makeEl('logo', 'logo', 'Logo', 5, 4, 15, 15, { borderRadius: 7.5, bgColor: '#ffffff', padding: 0.5 }, { shape: 'circle', fit: 'cover' }, { zIndex: 5 }),
          makeEl('company', 'company_info', 'Store (Light)', 23, 4, 53, 17, { color: '#ffffff', fontSize: 7.5 }, { showName: true, showPhone: true, showTaxId: true }, { zIndex: 6 }),
          makeEl('header', 'doc_header', 'Receipt Badge', 4, 27, 72, 13, { textAlign: 'center', color: '#0284c7', fontSize: 10.5, fontWeight: '800' }, { title: 'OFFICIAL RECEIPT', showNumber: true, showStatus: false }, { zIndex: 7 }),
          makeEl('meta', 'meta_grid', 'Sale Info', 4, 42, 72, 16, { fontSize: 7.5, bgColor: '#f8fafc', borderRadius: 2, padding: 2 }, { showIssueDate: true, showCustomer: true, showServedBy: true }, { zIndex: 8 }),
          makeEl('table', 'items_table', 'Items', 4, 61, 72, 54, { fontSize: 7.6, tableHeaderBg: '#0284c7', tableHeaderColor: '#ffffff', tableStyle: 'modern', tableCompact: true, tableStriped: true }, { showQty: true, showUnit: false, showTotal: true }, { zIndex: 9 }),
          makeEl('totals', 'totals_box', 'Totals', 4, 118, 72, 28, { fontSize: 8.2, grandBg: '#0f172a', grandColor: '#ffffff', borderRadius: 2, padding: 2 }, { showSubtotal: true, showDiscount: true, showPaid: true, grandLabel: 'TOTAL PAID' }, { zIndex: 10 }),
          makeEl('payment', 'payment_info', 'Till / Paybill', 4, 149, 72, 18, { fontSize: 7, bgColor: '#f1f5f9', borderRadius: 2, padding: 2 }, { heading: 'PAYBILL / TILL', showBank: false, showMpesa: true, showSummary: true }, { zIndex: 11 }),
          makeEl('qr', 'qr_code', 'Receipt QR', 27, 170, 26, 26, { color: '#0f172a' }, { value: '{{company_name}}|{{doc_number}}|{{total}}', caption: 'Verify Receipt' }, { zIndex: 12 }),
          makeEl('footer', 'text_block', 'Thanks', 4, 202, 72, 12, { fontSize: 7, textAlign: 'center', color: '#475569' }, { text: '{{footer_note}}' }, { zIndex: 13 }),
        ],
      },
    },

    // ── POS RECEIPT 4: Retail Counter Slip A5 ──
    {
      preset_key: 'pos_retail_a5',
      doc_type: 'pos_receipt',
      name: 'Retail Counter Slip (A5)',
      description: 'Full A5 customer counter receipt with itemized columns, payment breakdown & customer sign-off.',
      paper_size: 'A5',
      width_mm: 148,
      height_mm: 210,
      orientation: 'portrait',
      layout: {
        margins: { top: 10, right: 10, bottom: 10, left: 10 },
        bgColor: '#ffffff',
        accentColor: '#059669',
        secondaryColor: '#0f172a',
        fontFamily: 'sans',
        baseFontSize: 8.5,
        pageBorder: false,
        watermark: { enabled: false, text: 'PAID', opacity: 0.08, angle: -30, autoStatus: false },
        elements: [
          makeEl('logo', 'logo', 'Logo', 10, 10, 16, 16, { borderRadius: 8 }, { shape: 'circle', fit: 'cover' }, { zIndex: 5 }),
          makeEl('company', 'company_info', 'Store Info', 29, 10, 64, 20, { fontSize: 8 }, { showName: true, showAddress: true, showPhone: true, showTaxId: true }, { zIndex: 6 }),
          makeEl('header', 'doc_header', 'Receipt Header', 96, 10, 42, 20, { textAlign: 'right', color: '#059669', fontSize: 13, fontWeight: '800' }, { title: 'RECEIPT', showNumber: true, showStatus: false }, { zIndex: 7 }),
          makeEl('div1', 'divider', 'Green Rule', 10, 33, 128, 2, { borderColor: '#059669', borderWidth: 1.5 }, {}, { zIndex: 8 }),
          makeEl('party', 'party_info', 'Customer', 10, 38, 66, 16, { fontSize: 8.5 }, { heading: 'CUSTOMER' }, { zIndex: 9 }),
          makeEl('meta', 'meta_grid', 'Sale Info', 80, 38, 58, 16, { fontSize: 8, textAlign: 'right' }, { showIssueDate: true, showServedBy: true }, { zIndex: 10 }),
          makeEl('table', 'items_table', 'Purchased Items', 10, 58, 128, 72, { fontSize: 8.2, tableHeaderBg: '#059669', tableHeaderColor: '#ffffff', tableStriped: true, tableStyle: 'modern', tableCompact: true }, { showQty: true, showUnit: true, showTotal: true }, { zIndex: 11 }),
          makeEl('totals', 'totals_box', 'Totals', 74, 135, 64, 30, { fontSize: 8.5, grandBg: '#059669', grandColor: '#ffffff', padding: 2 }, { showSubtotal: true, showDiscount: true, showPaid: true, grandLabel: 'TOTAL PAID' }, { zIndex: 12 }),
          makeEl('sig', 'signature', 'Cashier Sign', 10, 140, 58, 24, { fontSize: 8 }, { label: 'Cashier / Stamp', showImage: true, showDateLine: false }, { zIndex: 13 }),
          makeEl('notes', 'text_block', 'Return Policy', 10, 174, 128, 18, { fontSize: 7.5, textAlign: 'center', color: '#475569' }, { text: '{{footer_note}}' }, { zIndex: 14 }),
        ],
      },
    },

    // ── QUOTATION 1: Executive Proposal A4 ──
    {
      preset_key: 'quo_executive_a4',
      doc_type: 'quotation',
      name: 'Executive Proposal (A4)',
      description: 'Polished A4 business quotation with validity date, pricing table, payment info & client acceptance.',
      paper_size: 'A4',
      width_mm: 210,
      height_mm: 297,
      orientation: 'portrait',
      layout: {
        margins: { top: 14, right: 14, bottom: 14, left: 14 },
        bgColor: '#ffffff',
        accentColor: '#4f46e5',
        secondaryColor: '#0f172a',
        fontFamily: 'sans',
        baseFontSize: 9.5,
        pageBorder: false,
        watermark: { enabled: false, text: 'QUOTE', opacity: 0.06, angle: -30, autoStatus: false },
        elements: [
          makeEl('top_bar', 'shape_box', 'Indigo Header Strip', 0, 0, 210, 7, { bgColor: '#4f46e5' }, {}, { zIndex: 1 }),
          makeEl('logo', 'logo', 'Logo', 14, 14, 22, 22, { borderRadius: 11 }, { shape: 'circle', fit: 'cover' }, { zIndex: 5 }),
          makeEl('company', 'company_info', 'Company', 40, 14, 90, 26, { fontSize: 9 }, { showName: true, showTagline: true, showAddress: true, showEmail: true, showPhone: true, showTaxId: true }, { zIndex: 6 }),
          makeEl('header', 'doc_header', 'Quotation Title', 132, 14, 64, 26, { textAlign: 'right', color: '#4f46e5', fontSize: 18, fontWeight: '800' }, { title: 'QUOTATION', showNumber: true, showStatus: true }, { zIndex: 7 }),
          makeEl('div1', 'divider', 'Divider', 14, 44, 182, 2, { borderColor: '#e2e8f0', borderWidth: 1 }, {}, { zIndex: 8 }),
          makeEl('party', 'party_info', 'Prepared For', 14, 50, 96, 22, { fontSize: 9.5 }, { heading: 'PREPARED FOR', showPhone: true, showAddress: true }, { zIndex: 9 }),
          makeEl('meta', 'meta_grid', 'Validity & Date', 118, 50, 78, 22, { fontSize: 9, textAlign: 'right', bgColor: '#eef2ff', borderRadius: 2, padding: 3 }, { showIssueDate: true, showDueDate: true }, { zIndex: 10 }),
          makeEl('table', 'items_table', 'Quoted Items', 14, 78, 182, 96, { fontSize: 9, tableHeaderBg: '#4f46e5', tableHeaderColor: '#ffffff', tableStriped: true, tableStyle: 'modern' }, { showQty: true, showUnit: true, showTotal: true }, { zIndex: 11 }),
          makeEl('totals', 'totals_box', 'Quote Total', 118, 180, 78, 34, { fontSize: 9.5, grandBg: '#4f46e5', grandColor: '#ffffff', padding: 3, borderColor: '#cbd5e1', borderWidth: 1, borderRadius: 2 }, { showSubtotal: true, showDiscount: true, showTax: true, grandLabel: 'ESTIMATED TOTAL' }, { zIndex: 12 }),
          makeEl('payment', 'payment_info', 'Payment Terms', 14, 180, 96, 34, { fontSize: 8.5, bgColor: '#f8fafc', borderRadius: 2, padding: 3 }, { heading: 'PAYMENT DETAILS', showBank: true, showMpesa: true }, { zIndex: 13 }),
          makeEl('notes', 'text_block', 'Quote Validity Notes', 14, 220, 182, 22, { fontSize: 8.5, color: '#475569' }, { text: 'This quotation is valid until {{due_date}}. Prices are subject to terms below.\n{{terms}}' }, { zIndex: 14 }),
          makeEl('sig1', 'signature', 'Prepared By', 14, 250, 74, 26, { fontSize: 8.5 }, { label: 'Prepared By ({{company_name}})', showImage: true, showDateLine: true }, { zIndex: 15 }),
          makeEl('sig2', 'signature', 'Client Acceptance', 120, 250, 76, 26, { fontSize: 8.5 }, { label: 'Client Acceptance & Signature', showImage: false, showDateLine: true }, { zIndex: 16 }),
        ],
      },
    },

    // ── QUOTATION 2: Quick Estimate A5 ──
    {
      preset_key: 'quo_compact_a5',
      doc_type: 'quotation',
      name: 'Quick Estimate Slip (A5)',
      description: 'Compact A5 price estimate sheet for quick over-the-counter or wholesale quotes.',
      paper_size: 'A5',
      width_mm: 148,
      height_mm: 210,
      orientation: 'portrait',
      layout: {
        margins: { top: 10, right: 10, bottom: 10, left: 10 },
        bgColor: '#ffffff',
        accentColor: '#0284c7',
        secondaryColor: '#0f172a',
        fontFamily: 'sans',
        baseFontSize: 8.5,
        pageBorder: false,
        watermark: { enabled: false, text: 'ESTIMATE', opacity: 0.06, angle: -30, autoStatus: false },
        elements: [
          makeEl('company', 'company_info', 'Company', 10, 10, 74, 20, { fontSize: 8.2 }, { showName: true, showPhone: true, showEmail: true }, { zIndex: 5 }),
          makeEl('header', 'doc_header', 'Quote Badge', 88, 10, 50, 20, { textAlign: 'right', color: '#0284c7', fontSize: 13, fontWeight: '800' }, { title: 'QUOTATION', showNumber: true, showStatus: true }, { zIndex: 6 }),
          makeEl('party', 'party_info', 'Client', 10, 34, 72, 16, { fontSize: 8.5 }, { heading: 'QUOTE FOR' }, { zIndex: 7 }),
          makeEl('meta', 'meta_grid', 'Valid Until', 86, 34, 52, 16, { fontSize: 8, textAlign: 'right' }, { showIssueDate: true, showDueDate: true }, { zIndex: 8 }),
          makeEl('table', 'items_table', 'Quoted Items', 10, 55, 128, 76, { fontSize: 8, tableHeaderBg: '#0f172a', tableHeaderColor: '#ffffff', tableCompact: true, tableStriped: true }, { showQty: true, showUnit: true, showTotal: true }, { zIndex: 9 }),
          makeEl('totals', 'totals_box', 'Total', 74, 136, 64, 28, { fontSize: 8.5, grandBg: '#0284c7', grandColor: '#ffffff', padding: 2 }, { showSubtotal: true, showDiscount: true, showTax: true, grandLabel: 'QUOTE TOTAL' }, { zIndex: 10 }),
          makeEl('notes', 'text_block', 'Note', 10, 172, 128, 22, { fontSize: 7.5, color: '#475569' }, { text: 'Valid until {{due_date}}. {{notes}}' }, { zIndex: 11 }),
        ],
      },
    },

    // ── WAYBILL 1: Thermal 4x6 Shipping Label (100x150mm) ──
    {
      preset_key: 'wb_label_4x6',
      doc_type: 'waybill',
      name: 'Thermal Shipping Label (100×150mm)',
      description: 'Standard 4×6" thermal parcel label with huge tracking barcode, FROM/TO boxes, COD stamp & QR.',
      paper_size: '100x150mm',
      width_mm: 100,
      height_mm: 150,
      orientation: 'portrait',
      layout: {
        margins: { top: 4, right: 4, bottom: 4, left: 4 },
        bgColor: '#ffffff',
        accentColor: '#0f172a',
        secondaryColor: '#0284c7',
        fontFamily: 'sans',
        baseFontSize: 8.5,
        pageBorder: true,
        pageBorderColor: '#0f172a',
        watermark: { enabled: false, text: '', opacity: 0.08, angle: -30, autoStatus: false },
        elements: [
          makeEl('logo', 'logo', 'Carrier Logo', 5, 5, 13, 13, { borderRadius: 6.5 }, { shape: 'circle', fit: 'cover' }, { zIndex: 5 }),
          makeEl('company', 'company_info', 'Carrier Name', 20, 5, 44, 14, { fontSize: 8 }, { showName: true, showPhone: true }, { zIndex: 6 }),
          makeEl('stamp', 'badge_stamp', 'Payment Badge', 65, 6, 30, 11, { bgColor: '#0f172a', color: '#ffffff', fontSize: 8.5, fontWeight: '800', textAlign: 'center', borderRadius: 1.5 }, { text: '{{payment_badge}}' }, { zIndex: 7 }),
          makeEl('div1', 'divider', 'Rule 1', 4, 20, 92, 2, { borderColor: '#0f172a', borderWidth: 1.5 }, {}, { zIndex: 8 }),
          makeEl('barcode', 'barcode', 'Tracking Barcode', 6, 23, 88, 22, { color: '#0f172a' }, { value: '{{doc_number}}', showText: true }, { zIndex: 9 }),
          makeEl('div2', 'divider', 'Rule 2', 4, 46, 92, 2, { borderColor: '#0f172a', borderWidth: 1 }, {}, { zIndex: 10 }),
          makeEl('from', 'text_block', 'FROM (Sender)', 5, 49, 90, 22, { fontSize: 8, bgColor: '#f8fafc', borderColor: '#cbd5e1', borderWidth: 1, padding: 2 }, { text: 'FROM: {{sender_name}} ({{sender_phone}})\nORIGIN: {{origin}}' }, { zIndex: 11 }),
          makeEl('to', 'text_block', 'TO (Recipient)', 5, 73, 90, 30, { fontSize: 9.5, fontWeight: '600', borderColor: '#0f172a', borderWidth: 1.5, padding: 2.5 }, { text: 'SHIP TO:\n{{recipient_name}}\nTel: {{recipient_phone}}\nDEST: {{destination}}' }, { zIndex: 12 }),
          makeEl('pkg', 'text_block', 'Parcel Details', 5, 106, 62, 34, { fontSize: 8, bgColor: '#f1f5f9', padding: 2.5, borderRadius: 1.5 }, { text: 'PACKAGE: {{package_desc}}\nFEE: {{total}}\nVEHICLE: {{vehicle_plate}}\nDATE: {{issue_date}}' }, { zIndex: 13 }),
          makeEl('qr', 'qr_code', 'Tracking QR', 70, 107, 25, 25, { color: '#0f172a' }, { value: '{{doc_number}}|{{destination}}|{{recipient_phone}}' }, { zIndex: 14 }),
          makeEl('foot', 'text_block', 'POD Line', 5, 141, 90, 6, { fontSize: 6.8, textAlign: 'center', color: '#475569' }, { text: 'Received in good condition · Sign: ___________________' }, { zIndex: 15 }),
        ],
      },
    },

    // ── WAYBILL 2: Full Dispatch Waybill (A5 Landscape) ──
    {
      preset_key: 'wb_dispatch_a5l',
      doc_type: 'waybill',
      name: 'Dispatch Waybill (A5 Landscape)',
      description: 'Wide horizontal courier waybill with sender/recipient columns, manifest details & sign-off.',
      paper_size: 'A5',
      width_mm: 148,
      height_mm: 210,
      orientation: 'landscape',
      layout: {
        margins: { top: 10, right: 10, bottom: 10, left: 10 },
        bgColor: '#ffffff',
        accentColor: '#0284c7',
        secondaryColor: '#0f172a',
        fontFamily: 'sans',
        baseFontSize: 9,
        pageBorder: true,
        pageBorderColor: '#cbd5e1',
        watermark: { enabled: false, text: '', opacity: 0.08, angle: -30, autoStatus: false },
        elements: [
          makeEl('logo', 'logo', 'Logo', 10, 10, 16, 16, { borderRadius: 8 }, { shape: 'circle', fit: 'cover' }, { zIndex: 5 }),
          makeEl('company', 'company_info', 'Courier Company', 29, 10, 74, 18, { fontSize: 8.5 }, { showName: true, showPhone: true, showAddress: true }, { zIndex: 6 }),
          makeEl('header', 'doc_header', 'Waybill ID', 132, 10, 68, 18, { textAlign: 'right', color: '#0284c7', fontSize: 14, fontWeight: '800' }, { title: 'COURIER WAYBILL', showNumber: true, showStatus: false }, { zIndex: 7 }),
          makeEl('div1', 'divider', 'Blue Rule', 10, 31, 190, 2, { borderColor: '#0284c7', borderWidth: 1.5 }, {}, { zIndex: 8 }),
          makeEl('from', 'text_block', 'Sender Block', 10, 37, 92, 32, { fontSize: 8.8, bgColor: '#f8fafc', borderColor: '#cbd5e1', borderWidth: 1, borderRadius: 2, padding: 3 }, { text: 'FROM (SENDER)\n{{sender_name}}\n{{sender_phone}}\nOrigin: {{origin}}' }, { zIndex: 9 }),
          makeEl('to', 'text_block', 'Recipient Block', 108, 37, 92, 32, { fontSize: 8.8, bgColor: '#f8fafc', borderColor: '#0284c7', borderWidth: 1, borderRadius: 2, padding: 3 }, { text: 'TO (RECIPIENT)\n{{recipient_name}}\n{{recipient_phone}}\nDestination: {{destination}}' }, { zIndex: 10 }),
          makeEl('pkg', 'text_block', 'Shipment Details', 10, 74, 128, 28, { fontSize: 9, bgColor: '#f1f5f9', borderRadius: 2, padding: 3.5 }, { text: 'Package: {{package_desc}}\nDispatch Fee: {{total}} · Payment: {{payment_badge}}\nVehicle: {{vehicle_plate}} · Dispatched: {{issue_date}}' }, { zIndex: 11 }),
          makeEl('barcode', 'barcode', 'Waybill Barcode', 142, 76, 58, 24, { color: '#0f172a' }, { value: '{{doc_number}}', showText: true }, { zIndex: 12 }),
          makeEl('sig1', 'signature', 'Dispatcher Sign', 10, 110, 74, 24, { fontSize: 8 }, { label: 'Dispatched By', showImage: true, showDateLine: true }, { zIndex: 13 }),
          makeEl('sig2', 'signature', 'Recipient Sign', 124, 110, 76, 24, { fontSize: 8 }, { label: 'Recipient Signature (POD)', showImage: false, showDateLine: true }, { zIndex: 14 }),
        ],
      },
    },

    // ── PAYSLIP 1: Corporate Payslip A4 ──
    {
      preset_key: 'ps_corporate_a4',
      doc_type: 'payslip',
      name: 'Corporate Payslip (A4)',
      description: 'Clean A4 employee salary statement with earnings, deductions, net take-home highlight & stamp.',
      paper_size: 'A4',
      width_mm: 210,
      height_mm: 297,
      orientation: 'portrait',
      layout: {
        margins: { top: 15, right: 15, bottom: 15, left: 15 },
        bgColor: '#ffffff',
        accentColor: '#0f766e',
        secondaryColor: '#0f172a',
        fontFamily: 'sans',
        baseFontSize: 9.5,
        pageBorder: false,
        watermark: { enabled: true, text: 'CONFIDENTIAL', opacity: 0.05, angle: -30, autoStatus: false },
        elements: [
          makeEl('top', 'shape_box', 'Teal Top Bar', 0, 0, 210, 7, { bgColor: '#0f766e' }, {}, { zIndex: 1 }),
          makeEl('logo', 'logo', 'Logo', 15, 14, 20, 20, { borderRadius: 10 }, { shape: 'circle', fit: 'cover' }, { zIndex: 5 }),
          makeEl('company', 'company_info', 'Employer Info', 39, 14, 92, 24, { fontSize: 9 }, { showName: true, showAddress: true, showEmail: true, showTaxId: true }, { zIndex: 6 }),
          makeEl('header', 'doc_header', 'Payslip Header', 135, 14, 60, 24, { textAlign: 'right', color: '#0f766e', fontSize: 17, fontWeight: '800' }, { title: 'PAYSLIP', showNumber: true, showStatus: false }, { zIndex: 7 }),
          makeEl('div1', 'divider', 'Rule', 15, 42, 180, 2, { borderColor: '#cbd5e1', borderWidth: 1 }, {}, { zIndex: 8 }),
          makeEl('party', 'party_info', 'Employee Details', 15, 48, 102, 26, { fontSize: 9.2, bgColor: '#f8fafc', borderRadius: 2, padding: 3 }, { heading: 'EMPLOYEE' }, { zIndex: 9 }),
          makeEl('meta', 'meta_grid', 'Pay Period & Method', 122, 48, 73, 26, { fontSize: 9, textAlign: 'right', bgColor: '#f0fdfa', borderColor: '#99f6e4', borderWidth: 1, borderRadius: 2, padding: 3 }, { showIssueDate: true, showPeriod: true, showPayout: true }, { zIndex: 10 }),
          makeEl('table', 'items_table', 'Earnings & Deductions', 15, 82, 180, 92, { fontSize: 9.2, tableHeaderBg: '#0f766e', tableHeaderColor: '#ffffff', tableStriped: true, tableStyle: 'modern' }, { showQty: false, showUnit: false, showTotal: true }, { zIndex: 11 }),
          makeEl('totals', 'totals_box', 'Net Pay Box', 115, 180, 80, 30, { fontSize: 10, grandBg: '#0f766e', grandColor: '#ffffff', borderRadius: 2.5, padding: 3 }, { showSubtotal: true, showDiscount: false, showTax: false, grandLabel: 'NET TAKE-HOME PAY' }, { zIndex: 12 }),
          makeEl('sig', 'signature', 'HR Approval', 15, 224, 76, 26, { fontSize: 8.5 }, { label: 'Payroll Officer / Company Stamp', showImage: true, showDateLine: true }, { zIndex: 13 }),
          makeEl('foot', 'text_block', 'Disclaimer', 15, 272, 180, 10, { fontSize: 7.5, textAlign: 'center', color: '#64748b' }, { text: 'System-generated confidential payslip · {{company_name}}' }, { zIndex: 14 }),
        ],
      },
    },

    // ── PAYSLIP 2: Compact Payroll Slip A5 ──
    {
      preset_key: 'ps_compact_a5',
      doc_type: 'payslip',
      name: 'Compact Payroll Slip (A5)',
      description: 'Condensed A5 payslip ideal for easy folding and envelope distribution.',
      paper_size: 'A5',
      width_mm: 148,
      height_mm: 210,
      orientation: 'portrait',
      layout: {
        margins: { top: 10, right: 10, bottom: 10, left: 10 },
        bgColor: '#ffffff',
        accentColor: '#0284c7',
        secondaryColor: '#0f172a',
        fontFamily: 'sans',
        baseFontSize: 8.5,
        pageBorder: false,
        watermark: { enabled: false, text: 'CONFIDENTIAL', opacity: 0.05, angle: -30, autoStatus: false },
        elements: [
          makeEl('company', 'company_info', 'Employer', 10, 10, 74, 18, { fontSize: 8 }, { showName: true, showPhone: true, showTaxId: true }, { zIndex: 5 }),
          makeEl('header', 'doc_header', 'Payslip', 88, 10, 50, 18, { textAlign: 'right', color: '#0284c7', fontSize: 13, fontWeight: '800' }, { title: 'PAYSLIP', showNumber: true }, { zIndex: 6 }),
          makeEl('party', 'party_info', 'Employee', 10, 32, 74, 18, { fontSize: 8.2 }, { heading: 'EMPLOYEE' }, { zIndex: 7 }),
          makeEl('meta', 'meta_grid', 'Period', 88, 32, 50, 18, { fontSize: 7.8, textAlign: 'right' }, { showIssueDate: true, showPeriod: true }, { zIndex: 8 }),
          makeEl('table', 'items_table', 'Breakdown', 10, 55, 128, 78, { fontSize: 8, tableHeaderBg: '#0f172a', tableHeaderColor: '#ffffff', tableCompact: true, tableStriped: true }, { showQty: false, showUnit: false, showTotal: true }, { zIndex: 9 }),
          makeEl('totals', 'totals_box', 'Net Pay', 68, 138, 70, 26, { fontSize: 9, grandBg: '#0284c7', grandColor: '#ffffff', padding: 2 }, { showSubtotal: false, showDiscount: false, showTax: false, grandLabel: 'NET PAY' }, { zIndex: 10 }),
          makeEl('sig', 'signature', 'Stamp', 10, 168, 60, 22, { fontSize: 7.5 }, { label: 'Authorized Stamp', showImage: true, showDateLine: false }, { zIndex: 11 }),
        ],
      },
    },

    // ── TICKET PASS 1: Perforated Venue Ticket (180x80mm) ──
    {
      preset_key: 'tkt_stub_180x80',
      doc_type: 'ticket_pass',
      name: 'Perforated Venue Ticket (180×80mm)',
      description: 'Horizontal event ticket stub with bold brand strip, tier badge, pass code & scannable gate QR.',
      paper_size: '180x80mm',
      width_mm: 180,
      height_mm: 80,
      orientation: 'portrait',
      layout: {
        margins: { top: 4, right: 4, bottom: 4, left: 4 },
        bgColor: '#ffffff',
        accentColor: '#7c3aed',
        secondaryColor: '#0f172a',
        fontFamily: 'sans',
        baseFontSize: 9,
        pageBorder: true,
        pageBorderColor: '#7c3aed',
        watermark: { enabled: false, text: 'ADMIT', opacity: 0.06, angle: -25, autoStatus: false },
        elements: [
          makeEl('left_strip', 'shape_box', 'Brand Sidebar', 0, 0, 12, 80, { bgColor: '#7c3aed' }, {}, { zIndex: 1 }),
          makeEl('stub_bg', 'shape_box', 'Gate Stub Background', 132, 0, 48, 80, { bgColor: '#f5f3ff' }, {}, { zIndex: 1 }),
          makeEl('logo', 'logo', 'Host Logo', 16, 7, 14, 14, { borderRadius: 7 }, { shape: 'circle', fit: 'cover' }, { zIndex: 5 }),
          makeEl('title', 'text_block', 'Event Title', 33, 7, 94, 22, { fontSize: 13, fontWeight: '800', color: '#0f172a' }, { text: '{{event_title}}\n{{tier_name}} · Admit {{admit_qty}}' }, { zIndex: 6 }),
          makeEl('attendee', 'text_block', 'Attendee Info', 16, 33, 110, 20, { fontSize: 9, color: '#334155' }, { text: 'ATTENDEE: {{customer_name}}\nHOST: {{company_name}} · PAID: {{total}}' }, { zIndex: 7 }),
          makeEl('barcode', 'barcode', 'Pass Barcode', 16, 56, 82, 18, { color: '#0f172a' }, { value: '{{doc_number}}', showText: true }, { zIndex: 8 }),
          makeEl('badge', 'badge_stamp', 'Tier Stamp', 102, 58, 25, 12, { bgColor: '#7c3aed', color: '#ffffff', fontSize: 8, fontWeight: '800', textAlign: 'center', borderRadius: 2 }, { text: 'VALID PASS' }, { zIndex: 9 }),
          makeEl('qr', 'qr_code', 'Gate Check-in QR', 139, 12, 34, 34, { color: '#0f172a', bgColor: '#ffffff' }, { value: '{{doc_number}}|{{customer_name}}', caption: 'GATE SCAN' }, { zIndex: 10 }),
          makeEl('code_lbl', 'text_block', 'Pass Code', 135, 56, 42, 16, { fontSize: 8.5, fontWeight: '800', textAlign: 'center', color: '#7c3aed' }, { text: '{{doc_number}}\nADMIT {{admit_qty}}' }, { zIndex: 11 }),
        ],
      },
    },

    // ── TICKET PASS 2: Thermal Gate Pass 80mm ──
    {
      preset_key: 'tkt_thermal_80',
      doc_type: 'ticket_pass',
      name: 'Thermal Gate Pass (80mm)',
      description: 'Fast 80mm thermal printer admission ticket with centered QR check-in code & barcode.',
      paper_size: '80mm',
      width_mm: 80,
      height_mm: 145,
      orientation: 'portrait',
      layout: {
        margins: { top: 4, right: 4, bottom: 4, left: 4 },
        bgColor: '#ffffff',
        accentColor: '#0f172a',
        secondaryColor: '#0284c7',
        fontFamily: 'mono',
        baseFontSize: 8,
        pageBorder: false,
        watermark: { enabled: false, text: '', opacity: 0.08, angle: -30, autoStatus: false },
        elements: [
          makeEl('top', 'shape_box', 'Header Band', 0, 0, 80, 14, { bgColor: '#0f172a' }, {}, { zIndex: 1 }),
          makeEl('top_txt', 'text_block', 'Official Pass', 4, 3, 72, 9, { color: '#ffffff', fontSize: 9, fontWeight: '800', textAlign: 'center' }, { text: '{{company_name}} · OFFICIAL PASS' }, { zIndex: 5 }),
          makeEl('ev', 'text_block', 'Event Info', 4, 18, 72, 24, { textAlign: 'center', fontSize: 10, fontWeight: '800' }, { text: '{{event_title}}\n{{tier_name}} (Admit {{admit_qty}})' }, { zIndex: 6 }),
          makeEl('div1', 'divider', 'Dash', 4, 44, 72, 2, { borderColor: '#0f172a', borderWidth: 1, borderStyle: 'dashed' }, {}, { zIndex: 7 }),
          makeEl('qr', 'qr_code', 'Check-in QR', 22, 48, 36, 36, { color: '#0f172a' }, { value: '{{doc_number}}|{{customer_name}}' }, { zIndex: 8 }),
          makeEl('code', 'badge_stamp', 'Ticket Code', 8, 87, 64, 12, { borderColor: '#0f172a', borderWidth: 1.5, borderStyle: 'dashed', fontSize: 10, fontWeight: '800', textAlign: 'center' }, { text: '{{doc_number}}' }, { zIndex: 9 }),
          makeEl('att', 'text_block', 'Attendee', 4, 103, 72, 18, { textAlign: 'center', fontSize: 8 }, { text: 'Attendee: {{customer_name}}\nPaid: {{total}} ({{payment_summary}})' }, { zIndex: 10 }),
          makeEl('bar', 'barcode', 'Barcode', 8, 123, 64, 16, { color: '#0f172a' }, { value: '{{doc_number}}', showText: false }, { zIndex: 11 }),
        ],
      },
    },
  ];

  // =========================================================================
  // Studio State
  // =========================================================================

  const studioState = {
    docType: 'invoice',
    savedTemplates: [],
    working: null, // deep clone of currently edited template
    selectedId: null,
    leftTab: 'blocks', // 'blocks' | 'layers'
    zoom: 1,
    snapMm: 2,
    previewMode: false,
    dirty: false,
    history: [],
    historyIdx: -1,
    isDragging: false,
    realRecords: [],
    selectedRealRecordId: '',
  };

  function deepClone(obj) {
    return JSON.parse(JSON.stringify(obj));
  }

  function effectivePageSize(tpl) {
    const w = Number(tpl.width_mm || 210);
    const h = Number(tpl.height_mm || 297);
    return tpl.orientation === 'landscape' ? { w: h, h: w } : { w, h };
  }

  function getDocTypeMeta(docType) {
    return DOC_TYPES.find((d) => d.id === docType) || DOC_TYPES[0];
  }

  function getPreset(presetKey) {
    return BUILTIN_PRESETS.find((p) => p.preset_key === presetKey) || BUILTIN_PRESETS[0];
  }

  function getActiveTemplateForType(docType, savedList) {
    const list = savedList || studioState.savedTemplates || [];
    const exactDefault = list.find((t) => t.doc_type === docType && t.is_default);
    if (exactDefault) return exactDefault;
    const anySaved = list.find((t) => t.doc_type === docType);
    if (anySaved) return anySaved;
    const meta = getDocTypeMeta(docType);
    const preset = getPreset(meta.defaultPreset);
    return {
      id: `preset:${preset.preset_key}`,
      is_preset: true,
      is_default: true,
      ...deepClone(preset),
    };
  }

  function setSavedTemplates(list) {
    studioState.savedTemplates = Array.isArray(list) ? list : [];
  }

  async function ensureTemplatesLoaded(ctx) {
    try {
      const list = await ctx.api('/documents/templates');
      setSavedTemplates(list);
      return list;
    } catch (_) {
      return studioState.savedTemplates || [];
    }
  }

  // =========================================================================
  // Sample & Real Document Data Normalization
  // =========================================================================

  function buildSampleData(docType, ctx) {
    const s = ctx.state.settings || {};
    const sym = s.currency_symbol || '$';
    const today = ctx.todayIso ? ctx.todayIso() : new Date().toISOString().slice(0, 10);
    const due = ctx.addDaysIso ? ctx.addDaysIso(s.payment_terms_days || 14) : today;
    if (docType === 'pos_receipt') {
      return normalizeDocData('pos_receipt', {
        sale_code: 'RCP-0148',
        sale_date: today,
        customer_name: 'Walk-in Customer',
        served_by: ctx.state.user?.full_name || 'Cashier 1',
        items: [
          { name: 'Arabica Espresso Blend (500g)', variant: 'Medium Roast', quantity: 2, unit_price_cents: 125000, line_total_cents: 250000 },
          { name: 'Organic Almond Milk 1L', quantity: 3, unit_price_cents: 45000, line_total_cents: 135000 },
          { name: 'Artisan Croissant', quantity: 2, unit_price_cents: 32000, line_total_cents: 64000 },
        ],
        subtotal_cents: 449000,
        discount_cents: 19000,
        tax_cents: 0,
        total_cents: 430000,
        amount_paid_cents: 430000,
        payment_summary: 'M-Pesa (RKL982XZ1)',
      }, ctx);
    }
    if (docType === 'quotation') {
      return normalizeDocData('quotation', {
        quote_no: 'QUO-0029',
        valid_until: due,
        customer_name: 'Savanna Trading Co. Ltd',
        status: 'draft',
        items: [
          { name: 'Commercial Espresso Grinder Pro', quantity: 2, unit_price_cents: 4850000, line_total_cents: 9700000 },
          { name: 'Installation & Barista Calibration', quantity: 1, unit_price_cents: 1500000, line_total_cents: 1500000 },
          { name: '12-Month Preventive Service Plan', quantity: 1, unit_price_cents: 1200000, line_total_cents: 1200000 },
        ],
        subtotal_cents: 12400000,
        discount_cents: 400000,
        tax_rate: s.default_tax_rate || 16,
        tax_cents: Math.round(12000000 * ((s.default_tax_rate || 16) / 100)),
        total_cents: 12000000 + Math.round(12000000 * ((s.default_tax_rate || 16) / 100)),
      }, ctx);
    }
    if (docType === 'waybill') {
      return normalizeDocData('waybill', {
        tracking_id: 'BZY-COU-84721',
        dispatched_at: today,
        sender_name: s.company_name || 'Bizzy Dispatch Hub',
        sender_phone: s.phone || '+254 712 000 111',
        origin: 'Nairobi CBD Hub',
        recipient_name: 'Amina Hassan · Coast Boutique',
        recipient_phone: '+254 722 998 441',
        destination: 'Mombasa Nyali Plaza, Suite 4B',
        package_desc: '2 Sealed Cartons — Fragile Electronics (6.4 kg)',
        fee_cents: 185000,
        payment_status: 'cod',
        vehicle_plate: 'KDL 428Z',
      }, ctx);
    }
    if (docType === 'payslip') {
      return normalizeDocData('payslip', {
        run: { run_code: 'PAY-2026-11', pay_period: 'November 2026', pay_date: today },
        slip: {
          employee_name: 'Grace Wanjiku',
          role_title: 'Operations Manager',
          department: 'Operations',
          payout_account: 'Bank',
          payout_details: 'Equity •••• 4419',
          base_salary_cents: 12000000,
          allowances_cents: 2500000,
          gross_cents: 14500000,
          tax_deduction_cents: 2650000,
          other_deduction_cents: 450000,
          advance_deduction_cents: 1000000,
          net_pay_cents: 10400000,
        },
      }, ctx);
    }
    if (docType === 'ticket_pass') {
      return normalizeDocData('ticket_pass', {
        ticket_code: 'BZY-EVT-904812',
        event_title: 'Bizzy Founders & Commerce Summit 2026',
        tier_name: 'VIP All-Access Pass',
        quantity: 1,
        attendee_name: 'Daniel Kamau',
        total_cents: 500000,
        payment_summary: 'M-Pesa',
      }, ctx);
    }
    // Default: invoice
    const taxRate = Number(s.default_tax_rate ?? 16);
    const sub = 18500000;
    const disc = 500000;
    const tax = Math.round((sub - disc) * (taxRate / 100));
    return normalizeDocData('invoice', {
      invoice_number: `${s.invoice_prefix || 'INV'}-0042`,
      status: 'sent',
      contact_name: 'Horizon Retail Group Ltd',
      contact_phone: '+254 700 555 820',
      contact_address: '4th Floor, Riverside Towers, Westlands',
      issue_date: today,
      due_date: due,
      paid_date: null,
      items: [
        { description: 'Annual Cloud ERP Workspace & POS Suite', quantity: 1, unit_price_cents: 12000000, line_total_cents: 12000000 },
        { description: 'Thermal Printer Setup & Staff Training', quantity: 2, unit_price_cents: 2250000, line_total_cents: 4500000 },
        { description: 'Custom Barcode & Inventory Import', quantity: 1, unit_price_cents: 2000000, line_total_cents: 2000000 },
      ],
      subtotal_cents: sub,
      discount_cents: disc,
      tax_rate: taxRate,
      tax_cents: tax,
      total_cents: sub - disc + tax,
      notes: s.preferences?.numbering?.default_invoice_notes || `Thank you for partnering with ${s.company_name || 'us'}! (${sym})`,
    }, ctx);
  }

  function normalizeDocData(docType, raw, ctx) {
    const s = ctx.state.settings || {};
    const p = s.preferences || {};
    const ident = p.identity || {};
    const bank = p.banking || {};
    const num = p.numbering || {};
    const taxCfg = p.tax || {};
    const fmtM = (c) => ctx.formatMoney(c);
    const fmtD = (d) => (ctx.formatDate ? ctx.formatDate(d) : String(d || ''));

    const bankLines = [
      bank.bank_name ? `Bank: ${bank.bank_name}` : '',
      bank.account_name ? `A/C Name: ${bank.account_name}` : '',
      bank.account_number ? `A/C No: ${bank.account_number}` : '',
      bank.branch_code ? `Branch: ${bank.branch_code}` : '',
      bank.swift_code ? `SWIFT: ${bank.swift_code}` : '',
    ].filter(Boolean);
    const mpesaLines = [
      bank.mpesa_paybill ? `M-Pesa Paybill: ${bank.mpesa_paybill}` : '',
      bank.mpesa_till ? `M-Pesa Till: ${bank.mpesa_till}` : '',
      bank.mpesa_account_ref ? `Ref: ${bank.mpesa_account_ref}` : '',
    ].filter(Boolean);

    const base = {
      docType,
      docTitle: getDocTypeMeta(docType).label.toUpperCase(),
      docNumber: '',
      status: '',
      issueDate: fmtD(ctx.todayIso ? ctx.todayIso() : ''),
      dueDate: '',
      paidDate: '',
      customerName: '',
      customerSub: '',
      customerPhone: '',
      customerAddress: '',
      servedBy: '',
      items: [],
      subtotalCents: 0,
      discountCents: 0,
      taxRate: Number(s.default_tax_rate || 0),
      taxLabel: taxCfg.tax_label || 'Tax',
      taxCents: 0,
      totalCents: 0,
      amountPaidCents: 0,
      paymentSummary: '',
      notes: '',
      terms: num.default_invoice_terms || '',
      footerNote: num.default_receipt_footer || 'Thank you for your business!',
      bankLines,
      mpesaLines,
      paymentInstructions: bank.payment_instructions || '',
      // Vertical extras
      senderName: '',
      senderPhone: '',
      origin: '',
      recipientName: '',
      recipientPhone: '',
      destination: '',
      packageDesc: '',
      vehiclePlate: '',
      paymentBadge: '',
      payPeriod: '',
      payoutMethod: '',
      eventTitle: '',
      tierName: '',
      admitQty: 1,
      // Company snapshot
      company: {
        name: s.company_name || 'Your Business',
        legalName: ident.legal_name || '',
        tagline: s.tagline || '',
        address: [s.address, ident.city, ident.country].filter(Boolean).join(', '),
        email: s.email || '',
        phone: s.phone || '',
        whatsapp: ident.whatsapp || '',
        website: ident.website || '',
        taxId: s.tax_id || '',
        regNo: ident.registration_number || '',
        logoSrc: ctx.businessLogoSrc ? ctx.businessLogoSrc() : '/assets/logo.png',
        hasCustomLogo: ctx.hasCustomLogo ? ctx.hasCustomLogo() : false,
        signatureSrc: ident.signature_data_url || ident.stamp_data_url || '',
        signatureLabel: ident.signature_label || 'Authorized Signature',
      },
    };

    if (docType === 'invoice') {
      base.docTitle = 'INVOICE';
      base.docNumber = raw.invoice_number || raw.sale_code || 'INV-0001';
      base.status = String(raw.status || 'sent').toUpperCase();
      base.issueDate = fmtD(raw.issue_date || raw.sale_date);
      base.dueDate = fmtD(raw.due_date);
      base.paidDate = raw.paid_date ? fmtD(raw.paid_date) : '';
      base.customerName = raw.contact_name || raw.customer_name || 'Customer';
      base.customerPhone = raw.contact_phone || '';
      base.customerAddress = raw.contact_address || '';
      base.items = (raw.items || []).map((it) => ({
        name: it.description || it.name || 'Item',
        variant: it.variant || '',
        qty: it.quantity ?? 1,
        unitCents: it.unit_price_cents ?? 0,
        totalCents: it.line_total_cents ?? 0,
      }));
      base.subtotalCents = raw.subtotal_cents ?? 0;
      base.discountCents = raw.discount_cents ?? 0;
      base.taxRate = raw.tax_rate ?? base.taxRate;
      base.taxCents = raw.tax_cents ?? 0;
      base.totalCents = raw.total_cents ?? 0;
      base.amountPaidCents = raw.amount_paid_cents ?? (raw.status === 'paid' ? base.totalCents : 0);
      base.paymentSummary = raw.payment_summary || '';
      base.notes = raw.notes || num.default_invoice_notes || '';
    } else if (docType === 'pos_receipt' || docType === 'quotation') {
      base.docTitle = docType === 'quotation' ? 'QUOTATION' : (raw.title_override || 'SALES RECEIPT').toUpperCase();
      base.docNumber = raw.sale_code || raw.quote_no || 'RCP-0001';
      base.status = String(raw.status || (docType === 'pos_receipt' ? 'PAID' : 'DRAFT')).toUpperCase();
      base.issueDate = fmtD(raw.sale_date || raw.created_at?.slice(0, 10) || ctx.todayIso());
      base.dueDate = raw.valid_until ? fmtD(raw.valid_until) : '';
      base.customerName = raw.customer_name || p.operations?.pos_walkin_label || 'Walk-in Customer';
      base.servedBy = raw.served_by || '';
      base.items = (raw.items || []).map((it) => ({
        name: it.name || it.description || 'Item',
        variant: it.variant || '',
        qty: it.quantity ?? 1,
        unitCents: it.unit_price_cents ?? 0,
        totalCents: it.line_total_cents ?? 0,
      }));
      base.subtotalCents = raw.subtotal_cents ?? raw.total_cents ?? 0;
      base.discountCents = raw.discount_cents ?? 0;
      base.taxRate = raw.tax_rate ?? 0;
      base.taxCents = raw.tax_cents ?? 0;
      base.totalCents = raw.total_cents ?? 0;
      base.amountPaidCents = raw.amount_paid_cents ?? (docType === 'pos_receipt' ? base.totalCents : 0);
      base.paymentSummary = raw.payment_summary || '';
      base.notes = raw.notes || '';
    } else if (docType === 'waybill') {
      base.docTitle = 'COURIER WAYBILL';
      base.docNumber = raw.tracking_id || 'BZY-COU-00001';
      base.status = String(raw.status || 'DISPATCHED').toUpperCase();
      base.issueDate = fmtD(raw.dispatched_at || ctx.todayIso());
      base.senderName = raw.sender_name || '';
      base.senderPhone = raw.sender_phone || '';
      base.origin = raw.origin || '';
      base.recipientName = raw.recipient_name || '';
      base.recipientPhone = raw.recipient_phone || '';
      base.destination = raw.destination || '';
      base.customerName = raw.recipient_name || '';
      base.packageDesc = raw.package_desc || '';
      base.vehiclePlate = raw.vehicle_plate || 'Unassigned';
      base.totalCents = raw.fee_cents ?? 0;
      base.paymentBadge = raw.payment_status === 'paid' ? 'PREPAID / PAID' : 'PAY ON DELIVERY (COD)';
    } else if (docType === 'payslip') {
      const run = raw.run || raw;
      const slip = raw.slip || raw;
      base.docTitle = 'PAYSLIP';
      base.docNumber = run.run_code || 'PAY-0001';
      base.status = 'PAID';
      base.issueDate = fmtD(run.pay_date || ctx.todayIso());
      base.payPeriod = run.pay_period || '';
      base.customerName = slip.employee_name || 'Employee';
      base.customerSub = [slip.role_title, slip.department ? `(${slip.department})` : ''].filter(Boolean).join(' ');
      base.payoutMethod = [slip.payout_account, slip.payout_details ? `(${slip.payout_details})` : ''].filter(Boolean).join(' ');
      base.items = [
        { name: 'Basic Salary', qty: 1, unitCents: slip.base_salary_cents || 0, totalCents: slip.base_salary_cents || 0 },
        { name: 'Allowances', qty: 1, unitCents: slip.allowances_cents || 0, totalCents: slip.allowances_cents || 0 },
        { name: 'Gross Pay', qty: 1, unitCents: slip.gross_cents || 0, totalCents: slip.gross_cents || 0, bold: true },
        { name: 'PAYE / Statutory Tax', qty: 1, unitCents: -(slip.tax_deduction_cents || 0), totalCents: -(slip.tax_deduction_cents || 0), negative: true },
        { name: 'Other Deductions', qty: 1, unitCents: -(slip.other_deduction_cents || 0), totalCents: -(slip.other_deduction_cents || 0), negative: true },
        { name: 'Salary Advance Recovery', qty: 1, unitCents: -(slip.advance_deduction_cents || 0), totalCents: -(slip.advance_deduction_cents || 0), negative: true },
      ];
      base.subtotalCents = slip.gross_cents || 0;
      base.totalCents = slip.net_pay_cents || 0;
    } else if (docType === 'ticket_pass') {
      base.docTitle = 'OFFICIAL PASS';
      base.docNumber = raw.ticket_code || 'BZY-EVT-000001';
      base.status = 'VALID';
      base.eventTitle = raw.event_title || 'Event';
      base.tierName = raw.tier_name || 'General';
      base.admitQty = raw.quantity || 1;
      base.customerName = raw.attendee_name || 'Guest';
      base.totalCents = raw.total_cents || 0;
      base.paymentSummary = raw.payment_summary || '';
    }

    // Build flat token map for {{merge_tag}} replacement
    base.tokens = {
      company_name: base.company.name,
      company_tagline: base.company.tagline,
      company_email: base.company.email,
      company_phone: base.company.phone,
      company_address: base.company.address,
      company_tax_id: base.company.taxId,
      doc_title: base.docTitle,
      doc_number: base.docNumber,
      status: base.status,
      issue_date: base.issueDate,
      due_date: base.dueDate,
      paid_date: base.paidDate,
      customer_name: base.customerName,
      served_by: base.servedBy,
      subtotal: fmtM(base.subtotalCents),
      discount: fmtM(base.discountCents),
      tax_amount: fmtM(base.taxCents),
      total: fmtM(base.totalCents),
      amount_paid: fmtM(base.amountPaidCents),
      payment_summary: base.paymentSummary,
      notes: base.notes,
      terms: base.terms,
      footer_note: base.footerNote,
      bank_details: base.bankLines.join(' · '),
      mpesa_details: base.mpesaLines.join(' · '),
      sender_name: base.senderName,
      sender_phone: base.senderPhone,
      origin: base.origin,
      recipient_name: base.recipientName,
      recipient_phone: base.recipientPhone,
      destination: base.destination,
      package_desc: base.packageDesc,
      vehicle_plate: base.vehiclePlate,
      payment_badge: base.paymentBadge,
      pay_period: base.payPeriod,
      payout_method: base.payoutMethod,
      event_title: base.eventTitle,
      tier_name: base.tierName,
      admit_qty: String(base.admitQty),
    };

    return base;
  }

  function resolveTokens(templateStr, tokens) {
    return String(templateStr || '').replace(/\{\{\s*([a-zA-Z0-9_]+)\s*\}\}/g, (_, key) => {
      return tokens[key] !== undefined ? String(tokens[key]) : '';
    });
  }

  // =========================================================================
  // Precision Millimeter Document Renderer (Canvas + Print/PDF)
  // =========================================================================

  function renderBlockInnerHtml(el, doc, layout, ctx) {
    const esc = ctx.esc;
    const fmtM = ctx.formatMoney;
    const st = el.style || {};
    const pr = el.props || {};
    const accent = layout.accentColor || '#0284c7';

    switch (el.type) {
      case 'shape_box':
        return '';

      case 'divider': {
        const bw = Math.max(0.5, Number(st.borderWidth || 1));
        const bs = st.borderStyle || 'solid';
        const bc = st.borderColor || '#cbd5e1';
        return `<div style="width:100%;height:100%;display:flex;align-items:center;"><div style="width:100%;border-top:${bw}px ${bs} ${bc};"></div></div>`;
      }

      case 'logo': {
        const shape = pr.shape || 'circle';
        const radius = shape === 'circle' ? '50%' : shape === 'rounded' ? '14%' : '0';
        const fit = pr.fit || (doc.company.hasCustomLogo ? 'cover' : 'contain');
        return `<img src="${esc(doc.company.logoSrc)}" alt="${esc(doc.company.name)}" style="width:100%;height:100%;object-fit:${fit};border-radius:${radius};display:block;" />`;
      }

      case 'company_info': {
        const c = doc.company;
        const lines = [];
        if (pr.showName !== false) {
          lines.push(`<div style="font-weight:800;font-size:${Math.max(10, (st.fontSize || 9.5) * 1.35)}pt;line-height:1.15;">${esc(c.name)}</div>`);
        }
        if (pr.showTagline && c.tagline) {
          lines.push(`<div style="opacity:0.8;font-size:${(st.fontSize || 9) * 0.92}pt;margin-top:0.5mm;">${esc(c.tagline)}</div>`);
        }
        if (pr.showAddress && c.address) {
          lines.push(`<div style="opacity:0.86;margin-top:0.7mm;">${esc(c.address)}</div>`);
        }
        const contactBits = [];
        if (pr.showPhone && c.phone) contactBits.push(c.phone);
        if (pr.showEmail && c.email) contactBits.push(c.email);
        if (pr.showWebsite && c.website) contactBits.push(c.website);
        if (contactBits.length) {
          lines.push(`<div style="opacity:0.86;margin-top:0.4mm;">${contactBits.map(esc).join(' · ')}</div>`);
        }
        if (pr.showTaxId && c.taxId) {
          lines.push(`<div style="opacity:0.8;margin-top:0.4mm;">Tax ID: ${esc(c.taxId)}</div>`);
        }
        return `<div style="line-height:1.35;">${lines.join('')}</div>`;
      }

      case 'doc_header': {
        const title = resolveTokens(pr.title || doc.docTitle, doc.tokens);
        const numColor = pr.lightNumber ? '#ffffff' : '#0f172a';
        const badgeBg = doc.status === 'PAID' || doc.status === 'VALID' ? '#dcfce7' : doc.status === 'OVERDUE' ? '#ffe4e6' : '#e0f2fe';
        const badgeFg = doc.status === 'PAID' || doc.status === 'VALID' ? '#166534' : doc.status === 'OVERDUE' ? '#9f1239' : '#075985';
        return `
          <div style="line-height:1.2;">
            <div style="font-size:${st.fontSize || 18}pt;font-weight:${st.fontWeight || '800'};letter-spacing:${st.letterSpacing || '0.03em'};color:${st.color || accent};">${esc(title)}</div>
            ${pr.showNumber !== false ? `<div style="font-size:${Math.max(8, (st.fontSize || 16) * 0.58)}pt;font-weight:700;margin-top:1mm;color:${numColor};font-variant-numeric:tabular-nums;">${esc(doc.docNumber)}</div>` : ''}
            ${pr.showStatus && doc.status ? `<div style="margin-top:1.2mm;"><span style="display:inline-block;padding:0.6mm 2.2mm;border-radius:999px;font-size:7pt;font-weight:800;letter-spacing:0.05em;background:${badgeBg};color:${badgeFg};">${esc(doc.status)}</span></div>` : ''}
          </div>
        `;
      }

      case 'party_info': {
        const heading = pr.heading || 'BILL TO';
        return `
          <div style="line-height:1.35;">
            <div style="font-size:${Math.max(6.5, (st.fontSize || 9) * 0.78)}pt;font-weight:800;letter-spacing:0.06em;text-transform:uppercase;opacity:0.65;">${esc(heading)}</div>
            <div style="font-size:${(st.fontSize || 9.5) * 1.18}pt;font-weight:700;margin-top:0.6mm;">${esc(doc.customerName || 'Customer')}</div>
            ${doc.customerSub ? `<div style="opacity:0.85;">${esc(doc.customerSub)}</div>` : ''}
            ${pr.showPhone && doc.customerPhone ? `<div style="opacity:0.8;">${esc(doc.customerPhone)}</div>` : ''}
            ${pr.showAddress && doc.customerAddress ? `<div style="opacity:0.8;">${esc(doc.customerAddress)}</div>` : ''}
          </div>
        `;
      }

      case 'meta_grid': {
        const rows = [];
        if (pr.showIssueDate !== false && doc.issueDate) rows.push(['Date', doc.issueDate]);
        if (pr.showDueDate && doc.dueDate) rows.push([doc.docType === 'quotation' ? 'Valid Until' : 'Due Date', doc.dueDate]);
        if (pr.showPaidDate && doc.paidDate) rows.push(['Paid Date', doc.paidDate]);
        if (pr.showPeriod && doc.payPeriod) rows.push(['Pay Period', doc.payPeriod]);
        if (pr.showPayout && doc.payoutMethod) rows.push(['Payout', doc.payoutMethod]);
        if (pr.showCustomer && doc.customerName) rows.push(['Customer', doc.customerName]);
        if (pr.showServedBy && doc.servedBy) rows.push(['Served By', doc.servedBy]);
        if (!rows.length) rows.push(['Ref', doc.docNumber]);
        return `
          <div style="display:flex;flex-direction:column;gap:0.8mm;line-height:1.3;font-variant-numeric:tabular-nums;">
            ${rows.map(([k, v]) => `
              <div style="display:flex;justify-content:space-between;gap:2mm;">
                <span style="opacity:0.7;font-weight:600;">${esc(k)}:</span>
                <span style="font-weight:700;">${esc(v)}</span>
              </div>
            `).join('')}
          </div>
        `;
      }

      case 'items_table': {
        const tblStyle = st.tableStyle || 'modern';
        const hdrBg = tblStyle === 'thermal' || tblStyle === 'minimal' ? 'transparent' : (st.tableHeaderBg || accent);
        const hdrFg = tblStyle === 'thermal' || tblStyle === 'minimal' ? (st.color || '#0f172a') : (st.tableHeaderColor || '#ffffff');
        const cellPad = st.tableCompact ? '1mm 1.2mm' : '1.8mm 2.2mm';
        const rowBorder = tblStyle === 'thermal'
          ? '1px dashed #94a3b8'
          : tblStyle === 'grid'
            ? `1px solid ${st.borderColor || '#94a3b8'}`
            : `1px solid ${st.borderColor || '#e2e8f0'}`;
        const showQty = pr.showQty !== false;
        const showUnit = pr.showUnit !== false;
        const showTotal = pr.showTotal !== false;
        const thExtra = tblStyle === 'thermal'
          ? 'border-bottom:1px dashed #0f172a;'
          : tblStyle === 'minimal'
            ? 'border-bottom:1.5px solid #0f172a;'
            : '';

        const headerCols = [
          `<th style="text-align:left;padding:${cellPad};background:${hdrBg};color:${hdrFg};${thExtra}">Description</th>`,
          showQty ? `<th style="text-align:right;padding:${cellPad};background:${hdrBg};color:${hdrFg};${thExtra}width:14%;">Qty</th>` : '',
          showUnit ? `<th style="text-align:right;padding:${cellPad};background:${hdrBg};color:${hdrFg};${thExtra}width:22%;">Rate</th>` : '',
          showTotal ? `<th style="text-align:right;padding:${cellPad};background:${hdrBg};color:${hdrFg};${thExtra}width:24%;">Amount</th>` : '',
        ].join('');

        const bodyRows = (doc.items || []).map((it, idx) => {
          const zebra = st.tableStriped && idx % 2 === 1 ? 'background:#f8fafc;' : '';
          const weight = it.bold ? 'font-weight:700;' : '';
          const negColor = it.negative ? 'color:#be123c;' : '';
          const gridBorder = tblStyle === 'grid' ? `border:${rowBorder};` : `border-bottom:${rowBorder};`;
          return `
            <tr style="${zebra}${weight}">
              <td style="padding:${cellPad};${gridBorder}">${esc(it.name)}${pr.showVariant !== false && it.variant ? ` <span style="opacity:0.65;font-size:0.88em;">(${esc(it.variant)})</span>` : ''}</td>
              ${showQty ? `<td style="text-align:right;padding:${cellPad};${gridBorder}font-variant-numeric:tabular-nums;">${esc(it.qty)}</td>` : ''}
              ${showUnit ? `<td style="text-align:right;padding:${cellPad};${gridBorder}font-variant-numeric:tabular-nums;${negColor}">${esc(fmtM(it.unitCents))}</td>` : ''}
              ${showTotal ? `<td style="text-align:right;padding:${cellPad};${gridBorder}font-weight:600;font-variant-numeric:tabular-nums;${negColor}">${esc(fmtM(it.totalCents))}</td>` : ''}
            </tr>
          `;
        }).join('');

        return `
          <table style="width:100%;border-collapse:collapse;font-size:${st.fontSize || 9}pt;">
            <thead><tr>${headerCols}</tr></thead>
            <tbody>${bodyRows || `<tr><td colspan="4" style="padding:${cellPad};opacity:0.6;">No line items</td></tr>`}</tbody>
          </table>
        `;
      }

      case 'totals_box': {
        const rows = [];
        if (pr.showSubtotal !== false) {
          rows.push(`<div style="display:flex;justify-content:space-between;padding:0.7mm 1.2mm;"><span>${doc.docType === 'payslip' ? 'Gross Pay' : 'Subtotal'}</span><span>${esc(fmtM(doc.subtotalCents))}</span></div>`);
        }
        if (pr.showDiscount !== false && doc.discountCents > 0) {
          rows.push(`<div style="display:flex;justify-content:space-between;padding:0.7mm 1.2mm;"><span>Discount</span><span>-${esc(fmtM(doc.discountCents))}</span></div>`);
        }
        if (pr.showTax !== false && (doc.taxCents > 0 || doc.taxRate > 0)) {
          rows.push(`<div style="display:flex;justify-content:space-between;padding:0.7mm 1.2mm;"><span>${esc(doc.taxLabel)} (${doc.taxRate}%)</span><span>${esc(fmtM(doc.taxCents))}</span></div>`);
        }
        const grandBg = st.grandBg || accent;
        const grandFg = st.grandColor || '#ffffff';
        rows.push(`
          <div style="display:flex;justify-content:space-between;align-items:center;padding:1.4mm 1.8mm;margin-top:1mm;background:${grandBg};color:${grandFg};border-radius:1.2mm;font-weight:800;font-size:${(st.fontSize || 9.5) * 1.1}pt;">
            <span>${esc(pr.grandLabel || 'TOTAL')}</span>
            <span>${esc(fmtM(doc.totalCents))}</span>
          </div>
        `);
        if (pr.showPaid && (doc.paymentSummary || doc.amountPaidCents > 0)) {
          const lbl = doc.paymentSummary ? `Paid (${doc.paymentSummary})` : 'Amount Paid';
          rows.push(`<div style="display:flex;justify-content:space-between;padding:0.8mm 1.2mm;font-size:${(st.fontSize || 9) * 0.88}pt;opacity:0.8;"><span>${esc(lbl)}</span><span>${esc(fmtM(doc.amountPaidCents))}</span></div>`);
        }
        return `<div style="font-variant-numeric:tabular-nums;line-height:1.3;">${rows.join('')}</div>`;
      }

      case 'payment_info': {
        const heading = pr.heading || 'PAYMENT INSTRUCTIONS';
        const lines = [];
        if (pr.showBank !== false && doc.bankLines.length) {
          lines.push(...doc.bankLines);
        }
        if (pr.showMpesa !== false && doc.mpesaLines.length) {
          lines.push(...doc.mpesaLines);
        }
        if (pr.showSummary && doc.paymentSummary) {
          lines.push(`Method: ${doc.paymentSummary}`);
        }
        if (doc.paymentInstructions) {
          lines.push(doc.paymentInstructions);
        }
        if (!lines.length) {
          lines.push('Configure Bank & M-Pesa Paybill/Till in Settings → Identity & Banking.');
        }
        return `
          <div style="line-height:1.38;">
            <div style="font-size:${Math.max(6.5, (st.fontSize || 8.5) * 0.85)}pt;font-weight:800;letter-spacing:0.05em;text-transform:uppercase;opacity:0.7;margin-bottom:0.8mm;">${esc(heading)}</div>
            ${lines.map((l) => `<div>${esc(l)}</div>`).join('')}
          </div>
        `;
      }

      case 'qr_code': {
        const val = resolveTokens(pr.value || '{{company_name}}|{{doc_number}}|{{total}}', doc.tokens);
        const svg = generateQrSvg(val, st.color || '#0f172a', st.bgColor && st.bgColor !== 'transparent' ? st.bgColor : '#ffffff');
        const cap = pr.caption ? `<div style="font-size:6.5pt;text-align:center;opacity:0.75;margin-top:0.5mm;">${esc(resolveTokens(pr.caption, doc.tokens))}</div>` : '';
        return `<div style="width:100%;height:100%;display:flex;flex-direction:column;align-items:center;justify-content:center;"><div style="width:100%;flex:1;min-height:0;">${svg}</div>${cap}</div>`;
      }

      case 'barcode': {
        const val = resolveTokens(pr.value || '{{doc_number}}', doc.tokens);
        const svg = generateBarcodeSvg(val, st.color || '#0f172a', pr.showText !== false);
        return `<div style="width:100%;height:100%;display:flex;align-items:center;justify-content:center;">${svg}</div>`;
      }

      case 'text_block': {
        const resolved = resolveTokens(pr.text || '', doc.tokens);
        const htmlLines = esc(resolved).replace(/\n/g, '<br/>');
        return `<div style="white-space:normal;word-break:break-word;line-height:${st.lineHeight || 1.38};">${htmlLines}</div>`;
      }

      case 'signature': {
        const label = resolveTokens(pr.label || doc.company.signatureLabel || 'Authorized Signature', doc.tokens);
        const imgHtml = pr.showImage !== false && doc.company.signatureSrc
          ? `<img src="${esc(doc.company.signatureSrc)}" alt="Signature" style="max-height:12mm;max-width:100%;object-fit:contain;margin-bottom:1mm;" />`
          : '<div style="height:10mm;"></div>';
        return `
          <div style="width:100%;height:100%;display:flex;flex-direction:column;justify-content:flex-end;">
            ${imgHtml}
            <div style="border-top:1px solid #64748b;padding-top:1mm;font-size:${st.fontSize || 8}pt;font-weight:600;display:flex;justify-content:space-between;gap:2mm;">
              <span>${esc(label)}</span>
              ${pr.showDateLine ? '<span style="opacity:0.7;">Date: ________</span>' : ''}
            </div>
          </div>
        `;
      }

      case 'badge_stamp': {
        const txt = resolveTokens(pr.text || '{{status}}', doc.tokens) || 'ORIGINAL';
        return `<div style="width:100%;height:100%;display:flex;align-items:center;justify-content:center;letter-spacing:0.06em;text-transform:uppercase;">${esc(txt)}</div>`;
      }

      default:
        return '';
    }
  }

  function renderDocumentSheetHtml(tpl, doc, ctx, options = {}) {
    const layout = tpl.layout || {};
    const { w, h } = effectivePageSize(tpl);
    const fontCss = FONT_FAMILIES[layout.fontFamily || 'sans'] || FONT_FAMILIES.sans;
    const isEditor = Boolean(options.editorMode);
    const selectedId = options.selectedId || null;
    const margins = layout.margins || { top: 10, right: 10, bottom: 10, left: 10 };
    const wm = layout.watermark || {};
    const wmText = wm.enabled
      ? (wm.autoStatus && doc.status ? doc.status : (wm.text || 'ORIGINAL'))
      : '';

    const elements = [...(layout.elements || [])].sort((a, b) => (a.zIndex || 0) - (b.zIndex || 0));

    const blocksHtml = elements
      .filter((el) => isEditor || el.visible !== false)
      .map((el) => {
        const st = el.style || {};
        const isSel = isEditor && el.id === selectedId;
        const hiddenCls = el.visible === false ? 'doc-el-hidden' : '';
        const lockedCls = el.locked ? 'doc-el-locked' : '';
        const bw = Number(st.borderWidth || 0);
        const borderCss = el.type === 'divider' || bw <= 0
          ? 'none'
          : `${bw}px ${st.borderStyle || 'solid'} ${st.borderColor || '#cbd5e1'}`;
        const fontFamCss = st.fontFamily && st.fontFamily !== 'inherit' && FONT_FAMILIES[st.fontFamily]
          ? FONT_FAMILIES[st.fontFamily]
          : 'inherit';
        const rotCss = el.rotate ? `transform:rotate(${Number(el.rotate)}deg);` : '';

        const inlineStyle = [
          `position:absolute`,
          `left:${Number(el.x)}mm`,
          `top:${Number(el.y)}mm`,
          `width:${Number(el.w)}mm`,
          `height:${Number(el.h)}mm`,
          `z-index:${Number(el.zIndex || 10)}`,
          `font-size:${Number(st.fontSize || layout.baseFontSize || 9.5)}pt`,
          `font-weight:${st.fontWeight || '400'}`,
          `font-family:${fontFamCss}`,
          `color:${st.color || '#0f172a'}`,
          `background:${st.bgColor || 'transparent'}`,
          `border:${borderCss}`,
          `border-radius:${Number(st.borderRadius || 0)}mm`,
          `padding:${Number(st.padding || 0)}mm`,
          `text-align:${st.textAlign || 'left'}`,
          `opacity:${el.visible === false ? 0.28 : (st.opacity ?? 1)}`,
          `box-sizing:border-box`,
          `overflow:hidden`,
          rotCss,
        ].join(';');

        const handles = isSel && !el.locked
          ? `
            <span class="doc-handle h-nw" data-resize="nw"></span>
            <span class="doc-handle h-n" data-resize="n"></span>
            <span class="doc-handle h-ne" data-resize="ne"></span>
            <span class="doc-handle h-e" data-resize="e"></span>
            <span class="doc-handle h-se" data-resize="se"></span>
            <span class="doc-handle h-s" data-resize="s"></span>
            <span class="doc-handle h-sw" data-resize="sw"></span>
            <span class="doc-handle h-w" data-resize="w"></span>
            <span class="doc-el-tag">${ctx.esc(el.label || el.type)} · ${Math.round(el.x)},${Math.round(el.y)}mm</span>
          `
          : isSel
            ? `<span class="doc-el-tag">🔒 ${ctx.esc(el.label || el.type)}</span>`
            : '';

        return `
          <div class="doc-el ${isEditor ? 'doc-el-editable' : ''} ${isSel ? 'doc-el-selected' : ''} ${hiddenCls} ${lockedCls}"
               data-el-id="${ctx.esc(el.id)}"
               style="${inlineStyle}">
            ${renderBlockInnerHtml(el, doc, layout, ctx)}
            ${handles}
          </div>
        `;
      })
      .join('');

    const marginGuide = isEditor
      ? `<div class="doc-margin-guide" style="top:${margins.top}mm;right:${margins.right}mm;bottom:${margins.bottom}mm;left:${margins.left}mm;"></div>`
      : '';

    const gridOverlay = isEditor && studioState.snapMm > 0
      ? `<div class="doc-grid-overlay" style="background-size:${studioState.snapMm}mm ${studioState.snapMm}mm;"></div>`
      : '';

    const watermarkHtml = wmText
      ? `<div class="doc-watermark" style="opacity:${Number(wm.opacity || 0.07)};transform:translate(-50%,-50%) rotate(${Number(wm.angle || -30)}deg);font-size:${Math.max(24, w * 0.24)}pt;">${ctx.esc(wmText)}</div>`
      : '';

    const pageBorderCss = layout.pageBorder
      ? `outline:1px solid ${layout.pageBorderColor || '#94a3b8'};outline-offset:-3mm;`
      : '';

    return `
      <div class="doc-sheet ${isEditor ? 'doc-sheet-editor' : ''}"
           style="width:${w}mm;height:${h}mm;background:${layout.bgColor || '#ffffff'};font-family:${fontCss};font-size:${layout.baseFontSize || 9.5}pt;color:#0f172a;position:relative;box-sizing:border-box;overflow:hidden;${pageBorderCss}">
        ${gridOverlay}
        ${marginGuide}
        ${watermarkHtml}
        ${blocksHtml}
        ${isEditor ? '<div class="doc-guides-layer" id="doc-guides-layer"></div>' : ''}
      </div>
    `;
  }

  // =========================================================================
  // Exact Physical Paper Size Print / PDF Engine
  // =========================================================================

  function printTemplateDocument(tpl, doc, ctx) {
    const { w, h } = effectivePageSize(tpl);
    let styleTag = document.getElementById('bizzy-dynamic-page-style');
    if (!styleTag) {
      styleTag = document.createElement('style');
      styleTag.id = 'bizzy-dynamic-page-style';
      document.head.appendChild(styleTag);
    }
    styleTag.textContent = `
      @media print {
        @page {
          size: ${w}mm ${h}mm;
          margin: 0;
        }
        html, body {
          margin: 0 !important;
          padding: 0 !important;
          width: ${w}mm !important;
          background: #ffffff !important;
          -webkit-print-color-adjust: exact !important;
          print-color-adjust: exact !important;
        }
        body > *:not(#bizzy-print-portal) {
          display: none !important;
        }
        #bizzy-print-portal {
          display: block !important;
          position: static !important;
          margin: 0 !important;
          padding: 0 !important;
          width: ${w}mm !important;
        }
        #bizzy-print-portal .doc-sheet {
          box-shadow: none !important;
          margin: 0 !important;
          page-break-after: avoid;
        }
      }
    `;

    let portal = document.getElementById('bizzy-print-portal');
    if (!portal) {
      portal = document.createElement('div');
      portal.id = 'bizzy-print-portal';
      document.body.appendChild(portal);
    }
    portal.innerHTML = renderDocumentSheetHtml(tpl, doc, ctx, { editorMode: false });

    const cleanup = () => {
      if (portal) portal.innerHTML = '';
      window.removeEventListener('afterprint', cleanup);
    };
    window.addEventListener('afterprint', cleanup);

    setTimeout(() => {
      window.print();
    }, 60);
  }

  function downloadStandaloneHtml(tpl, doc, ctx) {
    const { w, h } = effectivePageSize(tpl);
    const sheet = renderDocumentSheetHtml(tpl, doc, ctx, { editorMode: false });
    const html = `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<title>${ctx.esc(doc.docTitle)} ${ctx.esc(doc.docNumber)}</title>
<style>
  @page { size: ${w}mm ${h}mm; margin: 0; }
  * { box-sizing: border-box; }
  body { margin: 0; padding: 20px; background: #e2e8f0; display: flex; justify-content: center; -webkit-print-color-adjust: exact; print-color-adjust: exact; }
  .doc-sheet { box-shadow: 0 12px 36px rgba(0,0,0,0.18); }
  .doc-watermark { position: absolute; left: 50%; top: 50%; font-weight: 900; letter-spacing: 0.12em; pointer-events: none; z-index: 2; user-select: none; white-space: nowrap; }
  @media print { body { padding: 0; background: #fff; } .doc-sheet { box-shadow: none; } }
</style>
</head>
<body>${sheet}</body>
</html>`;
    const blob = new Blob([html], { type: 'text/html;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `${(doc.docNumber || tpl.doc_type || 'document').replace(/[^a-zA-Z0-9_-]/g, '_')}.html`;
    a.click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  }

  // =========================================================================
  // Unified Print Preview Modal (Used by Invoices, PoS, Waybills, Payslips, Passes)
  // =========================================================================

  async function openDocumentPrintModal(docType, rawData, ctx, opts = {}) {
    await ensureTemplatesLoaded(ctx);
    const doc = normalizeDocData(docType, rawData, ctx);
    const savedForType = (studioState.savedTemplates || []).filter((t) => t.doc_type === docType);
    const presetsForType = BUILTIN_PRESETS.filter((p) => p.doc_type === docType);
    let currentTpl = getActiveTemplateForType(docType, studioState.savedTemplates);

    const modalTitle = opts.title || `${doc.docTitle} · ${doc.docNumber}`;

    const optionItems = [
      ...(savedForType.length ? [
        `<optgroup label="Your Saved Templates">${savedForType.map((t) => `<option value="saved:${ctx.esc(t.id)}" ${currentTpl.id === t.id ? 'selected' : ''}>${ctx.esc(t.name)} (${ctx.esc(t.paper_size)})${t.is_default ? ' ★ Active' : ''}</option>`).join('')}</optgroup>`,
      ] : []),
      `<optgroup label="Built-in Presets">${presetsForType.map((p) => `<option value="preset:${ctx.esc(p.preset_key)}" ${currentTpl.id === `preset:${p.preset_key}` ? 'selected' : ''}>${ctx.esc(p.name)}</option>`).join('')}</optgroup>`,
    ].join('');

    const computeScale = (tpl) => {
      const { w } = effectivePageSize(tpl);
      const pxWidth = w * 3.7795275591;
      const avail = Math.min(780, window.innerWidth - 110);
      if (w <= 105) return Math.min(1.45, Math.max(0.85, avail / (pxWidth * 1.6)));
      return Math.min(1, avail / pxWidth);
    };

    const renderPreviewStage = (tpl) => {
      const { w, h } = effectivePageSize(tpl);
      const scale = computeScale(tpl);
      const pxW = Math.round(w * 3.7795275591 * scale);
      const pxH = Math.round(h * 3.7795275591 * scale);
      return `
        <div class="doc-modal-meta-bar">
          <span><strong>Paper:</strong> ${ctx.esc(tpl.paper_size)} (${w} × ${h} mm · ${ctx.esc(tpl.orientation)})</span>
          <span><strong>Template:</strong> ${ctx.esc(tpl.name)}</span>
        </div>
        <div class="doc-modal-stage">
          <div style="width:${pxW}px;height:${pxH}px;position:relative;margin:0 auto;">
            <div style="transform:scale(${scale});transform-origin:top left;display:inline-block;box-shadow:0 12px 34px rgba(15,23,42,0.18);">
              ${renderDocumentSheetHtml(tpl, doc, ctx, { editorMode: false })}
            </div>
          </div>
        </div>
      `;
    };

    ctx.openModal({
      title: modalTitle,
      large: true,
      bodyHtml: `
        <div class="doc-modal-toolbar no-print">
          <div style="display:flex;align-items:center;gap:8px;flex:1;min-width:200px;">
            <label style="font-size:12px;font-weight:700;color:var(--text-muted);white-space:nowrap;">Template:</label>
            <select class="select" id="doc-modal-tpl-sel" style="max-width:340px;">${optionItems}</select>
          </div>
          <div style="display:flex;gap:8px;flex-wrap:wrap;">
            <button type="button" class="btn btn-secondary btn-sm" id="doc-modal-customize">✎ Edit Layout in Studio</button>
            <button type="button" class="btn btn-secondary btn-sm" id="doc-modal-html">⬇ HTML</button>
          </div>
        </div>
        <div id="doc-modal-preview-wrap">${renderPreviewStage(currentTpl)}</div>
      `,
      footerHtml: `
        <button class="btn btn-secondary" id="doc-modal-close">Close</button>
        <button class="btn btn-primary" id="doc-modal-print">🖨 Print / Save PDF</button>
      `,
      onMount: () => {
        const sel = document.getElementById('doc-modal-tpl-sel');
        const wrap = document.getElementById('doc-modal-preview-wrap');
        sel.onchange = () => {
          const val = sel.value;
          if (val.startsWith('saved:')) {
            const id = val.slice(6);
            currentTpl = savedForType.find((t) => t.id === id) || currentTpl;
          } else if (val.startsWith('preset:')) {
            const key = val.slice(7);
            const p = getPreset(key);
            currentTpl = { id: `preset:${p.preset_key}`, is_preset: true, ...deepClone(p) };
          }
          wrap.innerHTML = renderPreviewStage(currentTpl);
        };
        document.getElementById('doc-modal-customize').onclick = () => {
          studioState.docType = docType;
          studioState.working = null;
          ctx.closeModal();
          ctx.navigate('doc_studio');
        };
        document.getElementById('doc-modal-html').onclick = () => downloadStandaloneHtml(currentTpl, doc, ctx);
        document.getElementById('doc-modal-close').onclick = ctx.closeModal;
        document.getElementById('doc-modal-print').onclick = () => printTemplateDocument(currentTpl, doc, ctx);

        if (docType === 'pos_receipt' && ctx.state.settings?.preferences?.operations?.pos_auto_print) {
          printTemplateDocument(currentTpl, doc, ctx);
        }
      },
    });
  }

  // =========================================================================
  // History (Undo / Redo) & Layout Reflow Helpers
  // =========================================================================

  function pushHistory() {
    if (!studioState.working) return;
    const snap = JSON.stringify(studioState.working);
    if (studioState.history[studioState.historyIdx] === snap) return;
    studioState.history = studioState.history.slice(0, studioState.historyIdx + 1);
    studioState.history.push(snap);
    if (studioState.history.length > 50) studioState.history.shift();
    studioState.historyIdx = studioState.history.length - 1;
  }

  function undo(root, ctx) {
    if (studioState.historyIdx <= 0) return;
    studioState.historyIdx--;
    studioState.working = JSON.parse(studioState.history[studioState.historyIdx]);
    studioState.dirty = true;
    renderStudioDom(root, ctx);
  }

  function redo(root, ctx) {
    if (studioState.historyIdx >= studioState.history.length - 1) return;
    studioState.historyIdx++;
    studioState.working = JSON.parse(studioState.history[studioState.historyIdx]);
    studioState.dirty = true;
    renderStudioDom(root, ctx);
  }

  function scaleLayoutToNewPageSize(tpl, oldW, oldH, newW, newH) {
    const sx = newW / Math.max(1, oldW);
    const sy = newH / Math.max(1, oldH);
    const els = tpl.layout?.elements || [];
    els.forEach((el) => {
      el.x = Math.round(el.x * sx * 10) / 10;
      el.y = Math.round(el.y * sy * 10) / 10;
      el.w = Math.max(8, Math.round(el.w * sx * 10) / 10);
      el.h = Math.max(2, Math.round(el.h * sy * 10) / 10);
      if (el.x + el.w > newW) el.w = Math.max(8, Math.round((newW - el.x) * 10) / 10);
      if (el.y + el.h > newH) el.y = Math.max(0, Math.round((newH - el.h) * 10) / 10);
      if (el.style?.fontSize && sx < 0.75) {
        el.style.fontSize = Math.max(6.5, Math.round(el.style.fontSize * Math.max(0.68, sx) * 10) / 10);
      }
    });
    if (tpl.layout?.margins) {
      const m = newW <= 85 ? 4 : newW <= 155 ? 8 : 14;
      tpl.layout.margins = { top: m, right: m, bottom: m, left: m };
    }
  }

  function loadWorkingTemplate(tpl) {
    studioState.working = deepClone(tpl);
    if (!studioState.working.layout) studioState.working.layout = {};
    if (!Array.isArray(studioState.working.layout.elements)) studioState.working.layout.elements = [];
    if (!studioState.working.layout.margins) studioState.working.layout.margins = { top: 10, right: 10, bottom: 10, left: 10 };
    if (!studioState.working.layout.watermark) {
      studioState.working.layout.watermark = { enabled: false, text: 'PAID', opacity: 0.08, angle: -30, autoStatus: false };
    }
    studioState.selectedId = null;
    studioState.dirty = false;
    studioState.history = [];
    studioState.historyIdx = -1;
    pushHistory();
    // Smart default zoom so 80mm/58mm receipts look spacious and A4 fits cleanly
    const { w } = effectivePageSize(studioState.working);
    studioState.zoom = w <= 65 ? 1.65 : w <= 95 ? 1.35 : w <= 160 ? 1.05 : 0.85;
  }

  // =========================================================================
  // Template Gallery Modal
  // =========================================================================

  function openGalleryModal(root, ctx) {
    let filterType = studioState.docType;
    const renderCards = () => {
      const presets = filterType === 'all' ? BUILTIN_PRESETS : BUILTIN_PRESETS.filter((p) => p.doc_type === filterType);
      return presets.map((p) => {
        const doc = buildSampleData(p.doc_type, ctx);
        const { w, h } = effectivePageSize(p);
        const thumbScale = Math.min(180 / (w * 3.78), 165 / (h * 3.78));
        const boxW = Math.round(w * 3.78 * thumbScale);
        const boxH = Math.round(h * 3.78 * thumbScale);
        const dtMeta = getDocTypeMeta(p.doc_type);
        return `
          <div class="doc-gallery-card">
            <div class="doc-gallery-thumb">
              <div style="width:${boxW}px;height:${boxH}px;position:relative;overflow:hidden;box-shadow:0 4px 14px rgba(15,23,42,0.16);background:#fff;">
                <div style="transform:scale(${thumbScale});transform-origin:top left;pointer-events:none;">
                  ${renderDocumentSheetHtml(p, doc, ctx, { editorMode: false })}
                </div>
              </div>
            </div>
            <div class="doc-gallery-info">
              <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;">
                <strong style="font-size:13px;">${ctx.esc(p.name)}</strong>
                <span class="badge badge-sky">${ctx.esc(p.paper_size)}</span>
              </div>
              <div style="font-size:11.5px;color:var(--text-muted);margin-top:3px;">${ctx.esc(p.description)}</div>
              <div style="display:flex;align-items:center;justify-content:space-between;margin-top:10px;gap:8px;">
                <span style="font-size:11px;color:var(--text-soft);">${ctx.esc(dtMeta.label)} · ${w}×${h}mm</span>
                <button type="button" class="btn btn-primary btn-sm" data-use-preset="${ctx.esc(p.preset_key)}">Use Template</button>
              </div>
            </div>
          </div>
        `;
      }).join('');
    };

    ctx.openModal({
      title: `Template Gallery (${BUILTIN_PRESETS.length} Ready-to-Edit Designs)`,
      large: true,
      bodyHtml: `
        <div class="doc-gallery-filters" id="doc-gal-filters">
          <button type="button" class="btn btn-sm ${filterType === 'all' ? 'btn-primary' : 'btn-secondary'}" data-gal-type="all">All (${BUILTIN_PRESETS.length})</button>
          ${DOC_TYPES.map((dt) => {
            const cnt = BUILTIN_PRESETS.filter((p) => p.doc_type === dt.id).length;
            return `<button type="button" class="btn btn-sm ${filterType === dt.id ? 'btn-primary' : 'btn-secondary'}" data-gal-type="${dt.id}">${ctx.esc(dt.label)} (${cnt})</button>`;
          }).join('')}
        </div>
        <div class="doc-gallery-grid" id="doc-gal-grid">${renderCards()}</div>
      `,
      footerHtml: `<button type="button" class="btn btn-secondary" id="doc-gal-close">Close</button>`,
      onMount: (backdrop) => {
        const wireCards = () => {
          backdrop.querySelectorAll('[data-use-preset]').forEach((btn) => {
            btn.onclick = () => {
              const p = getPreset(btn.dataset.usePreset);
              studioState.docType = p.doc_type;
              loadWorkingTemplate({
                id: `preset:${p.preset_key}`,
                is_preset: true,
                is_default: true,
                ...deepClone(p),
              });
              studioState.dirty = true;
              ctx.closeModal();
              ctx.toast(`Loaded "${p.name}" — customize positions & click Save!`, 'success');
              renderStudioDom(root, ctx);
            };
          });
        };
        wireCards();
        backdrop.querySelectorAll('[data-gal-type]').forEach((b) => {
          b.onclick = () => {
            filterType = b.dataset.galType;
            backdrop.querySelectorAll('[data-gal-type]').forEach((x) => {
              x.classList.toggle('btn-primary', x.dataset.galType === filterType);
              x.classList.toggle('btn-secondary', x.dataset.galType !== filterType);
            });
            document.getElementById('doc-gal-grid').innerHTML = renderCards();
            wireCards();
          };
        });
        document.getElementById('doc-gal-close').onclick = ctx.closeModal;
      },
    });
  }

  // =========================================================================
  // Studio Main Entry & Full Visual Editor Rendering
  // =========================================================================

  async function render(root, ctx) {
    await ensureTemplatesLoaded(ctx);
    if (!studioState.working || studioState.working.doc_type !== studioState.docType) {
      const active = getActiveTemplateForType(studioState.docType, studioState.savedTemplates);
      loadWorkingTemplate(active);
    }
    // Load real invoices/records in background for optional real-data preview
    if (studioState.docType === 'invoice') {
      try {
        studioState.realRecords = await ctx.api('/invoices');
      } catch (_) {
        studioState.realRecords = [];
      }
    } else {
      studioState.realRecords = [];
    }
    renderStudioDom(root, ctx);
  }

  function getPreviewDoc(ctx) {
    if (studioState.docType === 'invoice' && studioState.selectedRealRecordId) {
      const found = (studioState.realRecords || []).find((r) => r.id === studioState.selectedRealRecordId);
      if (found) return normalizeDocData('invoice', found, ctx);
    }
    return buildSampleData(studioState.docType, ctx);
  }

  function renderRulers(wMm, hMm, zoom) {
    const pxPerMm = 3.7795275591 * zoom;
    const step = zoom >= 1.2 ? 10 : 20;
    let hTicks = '';
    for (let x = 0; x <= wMm; x += step) {
      hTicks += `<span class="doc-ruler-tick-h" style="left:${(x * pxPerMm).toFixed(1)}px;">${x}</span>`;
    }
    let vTicks = '';
    for (let y = 0; y <= hMm; y += step) {
      vTicks += `<span class="doc-ruler-tick-v" style="top:${(y * pxPerMm).toFixed(1)}px;">${y}</span>`;
    }
    return {
      hHtml: `<div class="doc-ruler-h" style="width:${Math.round(wMm * pxPerMm)}px;">${hTicks}</div>`,
      vHtml: `<div class="doc-ruler-v" style="height:${Math.round(hMm * pxPerMm)}px;">${vTicks}</div>`,
    };
  }

  function renderStudioDom(root, ctx) {
    const tpl = studioState.working;
    if (!tpl) return;
    const isAdmin = ctx.state.user?.role === 'admin';
    const doc = getPreviewDoc(ctx);
    const { w, h } = effectivePageSize(tpl);
    const zoom = studioState.zoom;
    const pxPerMm = 3.7795275591 * zoom;
    const scaledW = Math.round(w * pxPerMm);
    const scaledH = Math.round(h * pxPerMm);
    const rulers = renderRulers(w, h, zoom);
    const savedForType = (studioState.savedTemplates || []).filter((t) => t.doc_type === studioState.docType);
    const presetsForType = BUILTIN_PRESETS.filter((p) => p.doc_type === studioState.docType);
    const selectedEl = (tpl.layout?.elements || []).find((e) => e.id === studioState.selectedId) || null;
    const isSavedInDb = tpl.id && !String(tpl.id).startsWith('preset:');

    const docTypeTabs = DOC_TYPES.map((dt) => {
      const activeForDt = getActiveTemplateForType(dt.id, studioState.savedTemplates);
      const active = studioState.docType === dt.id;
      return `
        <button type="button" class="doc-type-tab ${active ? 'active' : ''}" data-doc-type="${dt.id}">
          <span>${ctx.esc(dt.shortLabel)}</span>
          <span class="doc-type-size-pill">${ctx.esc(activeForDt.paper_size)}</span>
        </button>
      `;
    }).join('');

    const blockGroups = ['Branding', 'Document', 'Financials', 'Scannable', 'Text & Shapes'];
    const leftPanelHtml = studioState.leftTab === 'blocks'
      ? `
        <div class="doc-palette">
          <div class="doc-palette-hint">Click any block to place it on your canvas, then grab &amp; drag anywhere.</div>
          ${blockGroups.map((grp) => `
            <div class="doc-palette-group">
              <div class="doc-palette-group-title">${grp}</div>
              <div class="doc-palette-grid">
                ${BLOCK_CATALOG.filter((b) => b.category === grp).map((b) => `
                  <button type="button" class="doc-palette-btn" data-add-block="${b.type}" title="${ctx.esc(b.desc)}">
                    <strong>+ ${ctx.esc(b.label)}</strong>
                    <span>${ctx.esc(b.desc)}</span>
                  </button>
                `).join('')}
              </div>
            </div>
          `).join('')}
        </div>
      `
      : `
        <div class="doc-layers">
          <div class="doc-palette-hint">${(tpl.layout.elements || []).length} elements on page · top renders in front</div>
          ${[...(tpl.layout.elements || [])].sort((a, b) => (b.zIndex || 0) - (a.zIndex || 0)).map((el) => `
            <div class="doc-layer-row ${el.id === studioState.selectedId ? 'active' : ''}" data-select-layer="${ctx.esc(el.id)}">
              <div style="min-width:0;flex:1;">
                <div style="font-weight:600;font-size:12px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">${ctx.esc(el.label || el.type)}</div>
                <div style="font-size:10.5px;color:var(--text-soft);">${Math.round(el.x)},${Math.round(el.y)}mm · ${Math.round(el.w)}×${Math.round(el.h)}</div>
              </div>
              <div class="doc-layer-actions">
                <button type="button" class="btn btn-ghost btn-sm" data-layer-vis="${ctx.esc(el.id)}" title="Toggle visibility">${el.visible === false ? '🙈' : '👁'}</button>
                <button type="button" class="btn btn-ghost btn-sm" data-layer-lock="${ctx.esc(el.id)}" title="Toggle lock">${el.locked ? '🔒' : '🔓'}</button>
                <button type="button" class="btn btn-ghost btn-sm" data-layer-del="${ctx.esc(el.id)}" title="Delete">✕</button>
              </div>
            </div>
          `).join('')}
        </div>
      `;

    const rightInspectorHtml = selectedEl
      ? renderElementInspectorHtml(selectedEl, tpl, ctx)
      : renderPageInspectorHtml(tpl, ctx);

    root.innerHTML = `
      <div class="doc-studio-shell">
        <!-- Document Type Selector Bar -->
        <div class="doc-studio-typebar">
          <div class="doc-type-tabs">${docTypeTabs}</div>
          <div style="display:flex;gap:8px;align-items:center;flex-wrap:wrap;">
            <button type="button" class="btn btn-secondary btn-sm" id="ds-open-gallery">🎨 Template Gallery (${BUILTIN_PRESETS.length})</button>
            <button type="button" class="btn btn-secondary btn-sm" id="ds-toggle-preview">${studioState.previewMode ? '✎ Back to Editor' : '👁 Clean Preview'}</button>
            <button type="button" class="btn btn-secondary btn-sm" id="ds-export-html">⬇ HTML</button>
            <button type="button" class="btn btn-primary btn-sm" id="ds-print-pdf">🖨 Test Print / PDF</button>
          </div>
        </div>

        <!-- Template Persistence & Actions Bar -->
        <div class="doc-studio-savebar">
          <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;flex:1;min-width:260px;">
            <select class="select" id="ds-template-picker" style="max-width:250px;">
              ${savedForType.length ? `<optgroup label="Saved Custom Templates">${savedForType.map((t) => `<option value="saved:${ctx.esc(t.id)}" ${tpl.id === t.id ? 'selected' : ''}>${ctx.esc(t.name)} (${ctx.esc(t.paper_size)})${t.is_default ? ' ★' : ''}</option>`).join('')}</optgroup>` : ''}
              <optgroup label="Built-in Presets">${presetsForType.map((p) => `<option value="preset:${ctx.esc(p.preset_key)}" ${tpl.id === `preset:${p.preset_key}` ? 'selected' : ''}>${ctx.esc(p.name)}</option>`).join('')}</optgroup>
            </select>
            <input class="input" id="ds-tpl-name" value="${ctx.esc(tpl.name)}" placeholder="Template name..." style="max-width:240px;font-weight:600;" ${isAdmin ? '' : 'disabled'} />
            <label style="display:inline-flex;align-items:center;gap:6px;font-size:12px;font-weight:600;cursor:pointer;white-space:nowrap;">
              <input type="checkbox" id="ds-is-default" ${tpl.is_default ? 'checked' : ''} ${isAdmin ? '' : 'disabled'} />
              Active default for ${ctx.esc(getDocTypeMeta(studioState.docType).shortLabel)}
            </label>
            ${studioState.dirty ? '<span class="badge badge-amber">Unsaved edits</span>' : '<span class="badge badge-emerald">Synced</span>'}
          </div>
          <div style="display:flex;align-items:center;gap:6px;flex-wrap:wrap;">
            <button type="button" class="btn btn-ghost btn-sm" id="ds-undo" ${studioState.historyIdx <= 0 ? 'disabled' : ''} title="Undo (Ctrl+Z)">↶ Undo</button>
            <button type="button" class="btn btn-ghost btn-sm" id="ds-redo" ${studioState.historyIdx >= studioState.history.length - 1 ? 'disabled' : ''} title="Redo (Ctrl+Y)">↷ Redo</button>
            ${isAdmin ? `
              <button type="button" class="btn btn-primary btn-sm" id="ds-save-btn">💾 ${isSavedInDb ? 'Save Changes' : 'Save Template'}</button>
              <button type="button" class="btn btn-secondary btn-sm" id="ds-save-copy-btn">Save As New</button>
              ${isSavedInDb ? '<button type="button" class="btn btn-danger btn-sm" id="ds-delete-btn">Delete</button>' : ''}
            ` : '<span style="font-size:11.5px;color:var(--text-muted);">Admin required to save templates</span>'}
          </div>
        </div>

        <!-- 3-Column Visual Editor Workspace -->
        <div class="doc-studio-workspace">
          <!-- Left Sidebar: Add Blocks & Layers -->
          <aside class="doc-studio-left">
            <div class="doc-panel-tabs">
              <button type="button" class="doc-panel-tab ${studioState.leftTab === 'blocks' ? 'active' : ''}" data-left-tab="blocks">+ Add Blocks</button>
              <button type="button" class="doc-panel-tab ${studioState.leftTab === 'layers' ? 'active' : ''}" data-left-tab="layers">Layers (${(tpl.layout.elements || []).length})</button>
            </div>
            <div class="doc-studio-scroll">${leftPanelHtml}</div>
          </aside>

          <!-- Center Stage: Paper Size Bar, Alignment Tools & Interactive Canvas -->
          <section class="doc-studio-center">
            <div class="doc-canvas-toolbar">
              <div style="display:flex;align-items:center;gap:6px;flex-wrap:wrap;">
                <select class="select" id="ds-paper-size" style="width:auto;max-width:210px;padding:5px 8px;font-size:12px;">
                  ${Object.values(PAPER_SIZES).map((ps) => `<option value="${ps.id}" ${tpl.paper_size === ps.id ? 'selected' : ''}>${ctx.esc(ps.label)}</option>`).join('')}
                </select>
                <div class="doc-dim-inputs" title="Page Width × Height in millimeters">
                  <input type="number" class="input num" id="ds-width-mm" value="${tpl.width_mm}" min="35" max="600" step="1" style="width:62px;padding:4px 6px;font-size:12px;" />
                  <span style="font-size:11px;color:var(--text-soft);">×</span>
                  <input type="number" class="input num" id="ds-height-mm" value="${tpl.height_mm}" min="35" max="1200" step="1" style="width:62px;padding:4px 6px;font-size:12px;" />
                  <span style="font-size:11px;color:var(--text-soft);">mm</span>
                </div>
                <button type="button" class="btn btn-secondary btn-sm" id="ds-toggle-orient" title="Swap Portrait / Landscape">${tpl.orientation === 'portrait' ? '▯ Portrait' : '▭ Landscape'}</button>
                <button type="button" class="btn btn-ghost btn-sm" id="ds-autofit-layout" title="Proportionally scale all elements to fit the current paper size">⤢ Scale to Fit</button>
              </div>
              <div style="display:flex;align-items:center;gap:6px;flex-wrap:wrap;">
                <select class="select" id="ds-snap-grid" style="width:auto;padding:4px 8px;font-size:12px;" title="Snap to Grid">
                  <option value="0" ${studioState.snapMm === 0 ? 'selected' : ''}>Grid: Free</option>
                  <option value="1" ${studioState.snapMm === 1 ? 'selected' : ''}>Snap: 1mm</option>
                  <option value="2" ${studioState.snapMm === 2 ? 'selected' : ''}>Snap: 2mm</option>
                  <option value="5" ${studioState.snapMm === 5 ? 'selected' : ''}>Snap: 5mm</option>
                  <option value="10" ${studioState.snapMm === 10 ? 'selected' : ''}>Snap: 10mm</option>
                </select>
                <div class="doc-zoom-group">
                  <button type="button" class="btn btn-ghost btn-sm" id="ds-zoom-out">−</button>
                  <span class="num" style="font-size:11.5px;font-weight:700;min-width:42px;text-align:center;">${Math.round(zoom * 100)}%</span>
                  <button type="button" class="btn btn-ghost btn-sm" id="ds-zoom-in">+</button>
                </div>
              </div>
            </div>

            ${selectedEl && !studioState.previewMode ? `
              <div class="doc-align-bar">
                <span style="font-size:11.5px;font-weight:700;color:var(--primary);margin-right:4px;">${ctx.esc(selectedEl.label || selectedEl.type)}</span>
                <button type="button" class="btn btn-ghost btn-sm" data-align="left" title="Align Left Margin">⟸ Left</button>
                <button type="button" class="btn btn-ghost btn-sm" data-align="centerH" title="Center Horizontally">↔ Center</button>
                <button type="button" class="btn btn-ghost btn-sm" data-align="right" title="Align Right Margin">Right ⟹</button>
                <button type="button" class="btn btn-ghost btn-sm" data-align="fullW" title="Expand Full Content Width">⇔ Full Width</button>
                <button type="button" class="btn btn-ghost btn-sm" data-align="front" title="Bring Forward">⬆ Front</button>
                <button type="button" class="btn btn-ghost btn-sm" data-align="back" title="Send Backward">⬇ Back</button>
                <button type="button" class="btn btn-ghost btn-sm" data-align="dup" title="Duplicate (Ctrl+D)">⧉ Duplicate</button>
                <button type="button" class="btn btn-danger btn-sm" data-align="del" title="Delete (Del)">✕ Remove</button>
              </div>
            ` : ''}

            <div class="doc-canvas-viewport" id="ds-viewport">
              <div class="doc-artboard-frame">
                <div class="doc-ruler-corner">mm</div>
                ${rulers.hHtml}
                ${rulers.vHtml}
                <div class="doc-artboard-host" id="ds-artboard-host" style="width:${scaledW}px;height:${scaledH}px;">
                  <div class="doc-artboard-scaler" style="transform:scale(${zoom});transform-origin:top left;">
                    ${renderDocumentSheetHtml(tpl, doc, ctx, { editorMode: !studioState.previewMode, selectedId: studioState.selectedId })}
                  </div>
                </div>
              </div>
            </div>
          </section>

          <!-- Right Inspector: Selected Element OR Page/Theme Settings -->
          <aside class="doc-studio-right">
            <div class="doc-inspector-header">
              <strong>${selectedEl ? `Inspector · ${ctx.esc(selectedEl.label || selectedEl.type)}` : 'Page & Document Settings'}</strong>
              ${selectedEl ? '<button type="button" class="btn btn-ghost btn-sm" id="ds-deselect-btn">Page Settings</button>' : ''}
            </div>
            <div class="doc-studio-scroll">${rightInspectorHtml}</div>
          </aside>
        </div>
      </div>
    `;

    wireStudioInteractions(root, ctx);
  }

  function renderPageInspectorHtml(tpl, ctx) {
    const lay = tpl.layout || {};
    const m = lay.margins || { top: 10, right: 10, bottom: 10, left: 10 };
    const wm = lay.watermark || {};
    return `
      <div class="doc-insp-section">
        <div class="doc-insp-title">Theme &amp; Typography</div>
        <div class="doc-insp-grid">
          <label class="doc-insp-field"><span>Accent Color</span><input type="color" id="pi-accent" value="${lay.accentColor || '#0284c7'}" /></label>
          <label class="doc-insp-field"><span>Page Background</span><input type="color" id="pi-bg" value="${lay.bgColor || '#ffffff'}" /></label>
          <label class="doc-insp-field full"><span>Base Font Family</span>
            <select class="select" id="pi-font">
              <option value="sans" ${lay.fontFamily === 'sans' ? 'selected' : ''}>Modern Sans-Serif (Inter / System)</option>
              <option value="serif" ${lay.fontFamily === 'serif' ? 'selected' : ''}>Corporate Classic Serif (Georgia)</option>
              <option value="mono" ${lay.fontFamily === 'mono' ? 'selected' : ''}>Thermal / Receipt Monospace</option>
              <option value="condensed" ${lay.fontFamily === 'condensed' ? 'selected' : ''}>Condensed Label Sans</option>
            </select>
          </label>
          <label class="doc-insp-field"><span>Base Font (pt)</span><input type="number" class="input num" id="pi-fontsize" value="${lay.baseFontSize || 9.5}" min="6" max="18" step="0.5" /></label>
          <label class="doc-insp-field"><span>Page Border</span>
            <select class="select" id="pi-border">
              <option value="0" ${!lay.pageBorder ? 'selected' : ''}>None</option>
              <option value="1" ${lay.pageBorder ? 'selected' : ''}>Framed</option>
            </select>
          </label>
        </div>
      </div>

      <div class="doc-insp-section">
        <div class="doc-insp-title">Safe Margins (mm)</div>
        <div class="doc-insp-grid">
          <label class="doc-insp-field"><span>Top</span><input type="number" class="input num" id="pi-mt" value="${m.top}" min="0" max="40" step="1" /></label>
          <label class="doc-insp-field"><span>Right</span><input type="number" class="input num" id="pi-mr" value="${m.right}" min="0" max="40" step="1" /></label>
          <label class="doc-insp-field"><span>Bottom</span><input type="number" class="input num" id="pi-mb" value="${m.bottom}" min="0" max="40" step="1" /></label>
          <label class="doc-insp-field"><span>Left</span><input type="number" class="input num" id="pi-ml" value="${m.left}" min="0" max="40" step="1" /></label>
        </div>
      </div>

      <div class="doc-insp-section">
        <div class="doc-insp-title">Diagonal Watermark</div>
        <div class="doc-insp-grid">
          <label class="doc-insp-check full"><input type="checkbox" id="pi-wm-en" ${wm.enabled ? 'checked' : ''} /> Enable page watermark</label>
          <label class="doc-insp-check full"><input type="checkbox" id="pi-wm-auto" ${wm.autoStatus ? 'checked' : ''} /> Auto-use document status (PAID / DRAFT)</label>
          <label class="doc-insp-field full"><span>Watermark Text</span><input type="text" class="input" id="pi-wm-text" value="${ctx.esc(wm.text || 'PAID')}" /></label>
          <label class="doc-insp-field"><span>Opacity</span><input type="number" class="input num" id="pi-wm-op" value="${wm.opacity ?? 0.08}" min="0.02" max="0.4" step="0.02" /></label>
          <label class="doc-insp-field"><span>Angle (°)</span><input type="number" class="input num" id="pi-wm-ang" value="${wm.angle ?? -30}" min="-90" max="90" step="5" /></label>
        </div>
      </div>

      ${studioState.docType === 'invoice' && studioState.realRecords.length > 0 ? `
        <div class="doc-insp-section">
          <div class="doc-insp-title">Live Data Preview</div>
          <label class="doc-insp-field full"><span>Preview Using Real Invoice</span>
            <select class="select" id="pi-real-rec">
              <option value="">Sample Showcase Invoice</option>
              ${studioState.realRecords.slice(0, 20).map((r) => `<option value="${ctx.esc(r.id)}" ${studioState.selectedRealRecordId === r.id ? 'selected' : ''}>${ctx.esc(r.invoice_number)} · ${ctx.esc(r.contact_name)}</option>`).join('')}
            </select>
          </label>
        </div>
      ` : ''}

      <div class="doc-insp-section">
        <div class="doc-insp-title">Quick Tips</div>
        <ul class="doc-tips-list">
          <li><strong>Drag</strong> any element directly on the page to move it.</li>
          <li><strong>Resize</strong> using the 8 blue handles around a selected element.</li>
          <li>Use <strong>Arrow keys</strong> to nudge by 1mm (<strong>Shift+Arrow</strong> for 5mm).</li>
          <li>Switch between <strong>Invoice</strong> (e.g. A4) and <strong>PoS Receipt</strong> (e.g. 80mm) at the top — each has its own independent template &amp; size!</li>
        </ul>
      </div>
    `;
  }

  function renderElementInspectorHtml(el, tpl, ctx) {
    const st = el.style || {};
    const pr = el.props || {};
    let specificHtml = '';

    if (el.type === 'text_block' || el.type === 'badge_stamp') {
      specificHtml = `
        <div class="doc-insp-section">
          <div class="doc-insp-title">Content &amp; Merge Tags</div>
          <textarea class="textarea" id="ei-prop-text" rows="4" style="font-size:12px;">${ctx.esc(pr.text || '')}</textarea>
          <div class="doc-tag-chips">
            ${MERGE_TAGS.slice(0, 14).map((t) => `<button type="button" class="doc-tag-chip" data-insert-tag="${ctx.esc(t)}">${ctx.esc(t)}</button>`).join('')}
          </div>
        </div>
      `;
    } else if (el.type === 'doc_header') {
      specificHtml = `
        <div class="doc-insp-section">
          <div class="doc-insp-title">Header Options</div>
          <div class="doc-insp-grid">
            <label class="doc-insp-field full"><span>Title Heading</span><input class="input" id="ei-prop-title" value="${ctx.esc(pr.title || '')}" /></label>
            <label class="doc-insp-check full"><input type="checkbox" data-prop-bool="showNumber" ${pr.showNumber !== false ? 'checked' : ''} /> Show document number</label>
            <label class="doc-insp-check full"><input type="checkbox" data-prop-bool="showStatus" ${pr.showStatus ? 'checked' : ''} /> Show status pill</label>
            <label class="doc-insp-check full"><input type="checkbox" data-prop-bool="lightNumber" ${pr.lightNumber ? 'checked' : ''} /> Light white document number (for dark banner)</label>
          </div>
        </div>
      `;
    } else if (el.type === 'company_info') {
      specificHtml = `
        <div class="doc-insp-section">
          <div class="doc-insp-title">Visible Company Fields</div>
          <div class="doc-insp-checks">
            <label class="doc-insp-check"><input type="checkbox" data-prop-bool="showName" ${pr.showName !== false ? 'checked' : ''} /> Company Name</label>
            <label class="doc-insp-check"><input type="checkbox" data-prop-bool="showTagline" ${pr.showTagline ? 'checked' : ''} /> Tagline</label>
            <label class="doc-insp-check"><input type="checkbox" data-prop-bool="showAddress" ${pr.showAddress ? 'checked' : ''} /> Address</label>
            <label class="doc-insp-check"><input type="checkbox" data-prop-bool="showPhone" ${pr.showPhone ? 'checked' : ''} /> Phone</label>
            <label class="doc-insp-check"><input type="checkbox" data-prop-bool="showEmail" ${pr.showEmail ? 'checked' : ''} /> Email</label>
            <label class="doc-insp-check"><input type="checkbox" data-prop-bool="showWebsite" ${pr.showWebsite ? 'checked' : ''} /> Website</label>
            <label class="doc-insp-check"><input type="checkbox" data-prop-bool="showTaxId" ${pr.showTaxId ? 'checked' : ''} /> Tax / VAT ID</label>
          </div>
        </div>
      `;
    } else if (el.type === 'party_info') {
      specificHtml = `
        <div class="doc-insp-section">
          <div class="doc-insp-title">Party / Client Options</div>
          <div class="doc-insp-grid">
            <label class="doc-insp-field full"><span>Section Label</span><input class="input" id="ei-prop-heading" value="${ctx.esc(pr.heading || 'BILL TO')}" /></label>
            <label class="doc-insp-check full"><input type="checkbox" data-prop-bool="showPhone" ${pr.showPhone ? 'checked' : ''} /> Show phone</label>
            <label class="doc-insp-check full"><input type="checkbox" data-prop-bool="showAddress" ${pr.showAddress ? 'checked' : ''} /> Show address</label>
          </div>
        </div>
      `;
    } else if (el.type === 'items_table') {
      specificHtml = `
        <div class="doc-insp-section">
          <div class="doc-insp-title">Table Style &amp; Columns</div>
          <div class="doc-insp-grid">
            <label class="doc-insp-field full"><span>Table Preset</span>
              <select class="select" id="ei-style-tableStyle">
                <option value="modern" ${(st.tableStyle || 'modern') === 'modern' ? 'selected' : ''}>Modern Shaded Header</option>
                <option value="minimal" ${st.tableStyle === 'minimal' ? 'selected' : ''}>Minimalist Underlined</option>
                <option value="grid" ${st.tableStyle === 'grid' ? 'selected' : ''}>Classic Full Grid</option>
                <option value="thermal" ${st.tableStyle === 'thermal' ? 'selected' : ''}>Thermal Dashed Receipt</option>
              </select>
            </label>
            <label class="doc-insp-field"><span>Header Fill</span><input type="color" id="ei-style-tableHeaderBg" value="${st.tableHeaderBg || tpl.layout?.accentColor || '#0284c7'}" /></label>
            <label class="doc-insp-field"><span>Header Text</span><input type="color" id="ei-style-tableHeaderColor" value="${st.tableHeaderColor || '#ffffff'}" /></label>
            <label class="doc-insp-check full"><input type="checkbox" data-style-bool="tableStriped" ${st.tableStriped ? 'checked' : ''} /> Alternating row stripes</label>
            <label class="doc-insp-check full"><input type="checkbox" data-style-bool="tableCompact" ${st.tableCompact ? 'checked' : ''} /> Compact padding</label>
            <label class="doc-insp-check"><input type="checkbox" data-prop-bool="showQty" ${pr.showQty !== false ? 'checked' : ''} /> Qty col</label>
            <label class="doc-insp-check"><input type="checkbox" data-prop-bool="showUnit" ${pr.showUnit !== false ? 'checked' : ''} /> Rate col</label>
            <label class="doc-insp-check"><input type="checkbox" data-prop-bool="showTotal" ${pr.showTotal !== false ? 'checked' : ''} /> Total col</label>
            <label class="doc-insp-check"><input type="checkbox" data-prop-bool="showVariant" ${pr.showVariant !== false ? 'checked' : ''} /> Variants</label>
          </div>
        </div>
      `;
    } else if (el.type === 'totals_box') {
      specificHtml = `
        <div class="doc-insp-section">
          <div class="doc-insp-title">Totals Box Options</div>
          <div class="doc-insp-grid">
            <label class="doc-insp-field full"><span>Grand Total Label</span><input class="input" id="ei-prop-grandLabel" value="${ctx.esc(pr.grandLabel || 'TOTAL')}" /></label>
            <label class="doc-insp-field"><span>Total Bar Bg</span><input type="color" id="ei-style-grandBg" value="${st.grandBg || tpl.layout?.accentColor || '#0284c7'}" /></label>
            <label class="doc-insp-field"><span>Total Bar Text</span><input type="color" id="ei-style-grandColor" value="${st.grandColor || '#ffffff'}" /></label>
            <label class="doc-insp-check"><input type="checkbox" data-prop-bool="showSubtotal" ${pr.showSubtotal !== false ? 'checked' : ''} /> Subtotal</label>
            <label class="doc-insp-check"><input type="checkbox" data-prop-bool="showDiscount" ${pr.showDiscount !== false ? 'checked' : ''} /> Discount</label>
            <label class="doc-insp-check"><input type="checkbox" data-prop-bool="showTax" ${pr.showTax !== false ? 'checked' : ''} /> Tax</label>
            <label class="doc-insp-check"><input type="checkbox" data-prop-bool="showPaid" ${pr.showPaid ? 'checked' : ''} /> Paid line</label>
          </div>
        </div>
      `;
    } else if (el.type === 'payment_info') {
      specificHtml = `
        <div class="doc-insp-section">
          <div class="doc-insp-title">Payment Block</div>
          <div class="doc-insp-grid">
            <label class="doc-insp-field full"><span>Heading</span><input class="input" id="ei-prop-heading" value="${ctx.esc(pr.heading || 'PAYMENT INSTRUCTIONS')}" /></label>
            <label class="doc-insp-check full"><input type="checkbox" data-prop-bool="showBank" ${pr.showBank !== false ? 'checked' : ''} /> Show Bank Account Details</label>
            <label class="doc-insp-check full"><input type="checkbox" data-prop-bool="showMpesa" ${pr.showMpesa !== false ? 'checked' : ''} /> Show M-Pesa Paybill / Till</label>
            <label class="doc-insp-check full"><input type="checkbox" data-prop-bool="showSummary" ${pr.showSummary ? 'checked' : ''} /> Show Payment Tender Summary</label>
          </div>
        </div>
      `;
    } else if (el.type === 'qr_code' || el.type === 'barcode') {
      specificHtml = `
        <div class="doc-insp-section">
          <div class="doc-insp-title">Encoded Scannable Data</div>
          <div class="doc-insp-grid">
            <label class="doc-insp-field full"><span>Data Expression</span><input class="input" id="ei-prop-value" value="${ctx.esc(pr.value || '{{doc_number}}')}" /></label>
            ${el.type === 'qr_code'
              ? `<label class="doc-insp-field full"><span>Caption</span><input class="input" id="ei-prop-caption" value="${ctx.esc(pr.caption || '')}" /></label>`
              : `<label class="doc-insp-check full"><input type="checkbox" data-prop-bool="showText" ${pr.showText !== false ? 'checked' : ''} /> Show human-readable text below bars</label>`}
          </div>
        </div>
      `;
    } else if (el.type === 'logo') {
      specificHtml = `
        <div class="doc-insp-section">
          <div class="doc-insp-title">Logo Shape</div>
          <div class="doc-insp-grid">
            <label class="doc-insp-field"><span>Shape</span>
              <select class="select" id="ei-prop-shape">
                <option value="circle" ${(pr.shape || 'circle') === 'circle' ? 'selected' : ''}>Circle</option>
                <option value="rounded" ${pr.shape === 'rounded' ? 'selected' : ''}>Rounded</option>
                <option value="square" ${pr.shape === 'square' ? 'selected' : ''}>Square</option>
              </select>
            </label>
            <label class="doc-insp-field"><span>Fit</span>
              <select class="select" id="ei-prop-fit">
                <option value="cover" ${(pr.fit || 'cover') === 'cover' ? 'selected' : ''}>Cover</option>
                <option value="contain" ${pr.fit === 'contain' ? 'selected' : ''}>Contain</option>
              </select>
            </label>
          </div>
        </div>
      `;
    } else if (el.type === 'signature') {
      specificHtml = `
        <div class="doc-insp-section">
          <div class="doc-insp-title">Signature Options</div>
          <div class="doc-insp-grid">
            <label class="doc-insp-field full"><span>Caption</span><input class="input" id="ei-prop-label" value="${ctx.esc(pr.label || 'Authorized Signature')}" /></label>
            <label class="doc-insp-check full"><input type="checkbox" data-prop-bool="showImage" ${pr.showImage !== false ? 'checked' : ''} /> Display uploaded signature/stamp</label>
            <label class="doc-insp-check full"><input type="checkbox" data-prop-bool="showDateLine" ${pr.showDateLine ? 'checked' : ''} /> Include date line</label>
          </div>
        </div>
      `;
    } else if (el.type === 'meta_grid') {
      specificHtml = `
        <div class="doc-insp-section">
          <div class="doc-insp-title">Visible Metadata Rows</div>
          <div class="doc-insp-checks">
            <label class="doc-insp-check"><input type="checkbox" data-prop-bool="showIssueDate" ${pr.showIssueDate !== false ? 'checked' : ''} /> Issue / Sale Date</label>
            <label class="doc-insp-check"><input type="checkbox" data-prop-bool="showDueDate" ${pr.showDueDate ? 'checked' : ''} /> Due / Valid Date</label>
            <label class="doc-insp-check"><input type="checkbox" data-prop-bool="showPaidDate" ${pr.showPaidDate ? 'checked' : ''} /> Paid Date</label>
            <label class="doc-insp-check"><input type="checkbox" data-prop-bool="showCustomer" ${pr.showCustomer ? 'checked' : ''} /> Customer Name</label>
            <label class="doc-insp-check"><input type="checkbox" data-prop-bool="showServedBy" ${pr.showServedBy ? 'checked' : ''} /> Served By / Cashier</label>
            <label class="doc-insp-check"><input type="checkbox" data-prop-bool="showPeriod" ${pr.showPeriod ? 'checked' : ''} /> Pay Period</label>
          </div>
        </div>
      `;
    }

    return `
      <div class="doc-insp-section">
        <div class="doc-insp-title">Position &amp; Geometry (mm)</div>
        <div class="doc-insp-grid">
          <label class="doc-insp-field full"><span>Layer Label</span><input class="input" id="ei-label" value="${ctx.esc(el.label || el.type)}" /></label>
          <label class="doc-insp-field"><span>X (mm)</span><input type="number" class="input num" id="ei-x" value="${el.x}" step="1" /></label>
          <label class="doc-insp-field"><span>Y (mm)</span><input type="number" class="input num" id="ei-y" value="${el.y}" step="1" /></label>
          <label class="doc-insp-field"><span>Width (mm)</span><input type="number" class="input num" id="ei-w" value="${el.w}" min="4" step="1" /></label>
          <label class="doc-insp-field"><span>Height (mm)</span><input type="number" class="input num" id="ei-h" value="${el.h}" min="2" step="1" /></label>
          <label class="doc-insp-field"><span>Z-Order</span><input type="number" class="input num" id="ei-z" value="${el.zIndex || 10}" min="0" max="99" /></label>
          <label class="doc-insp-field"><span>Rotate (°)</span><input type="number" class="input num" id="ei-rot" value="${el.rotate || 0}" min="-180" max="180" step="5" /></label>
          <label class="doc-insp-check"><input type="checkbox" id="ei-vis" ${el.visible !== false ? 'checked' : ''} /> Visible</label>
          <label class="doc-insp-check"><input type="checkbox" id="ei-lock" ${el.locked ? 'checked' : ''} /> Locked</label>
        </div>
      </div>

      ${specificHtml}

      <div class="doc-insp-section">
        <div class="doc-insp-title">Typography &amp; Appearance</div>
        <div class="doc-insp-grid">
          <label class="doc-insp-field"><span>Font Size (pt)</span><input type="number" class="input num" id="ei-s-fontSize" value="${st.fontSize || 9.5}" min="5" max="42" step="0.5" /></label>
          <label class="doc-insp-field"><span>Weight</span>
            <select class="select" id="ei-s-fontWeight">
              <option value="400" ${(st.fontWeight || '400') === '400' ? 'selected' : ''}>Regular</option>
              <option value="600" ${st.fontWeight === '600' ? 'selected' : ''}>Semi-Bold</option>
              <option value="700" ${st.fontWeight === '700' ? 'selected' : ''}>Bold</option>
              <option value="800" ${st.fontWeight === '800' ? 'selected' : ''}>Extra Bold</option>
            </select>
          </label>
          <label class="doc-insp-field"><span>Align</span>
            <select class="select" id="ei-s-textAlign">
              <option value="left" ${(st.textAlign || 'left') === 'left' ? 'selected' : ''}>Left</option>
              <option value="center" ${st.textAlign === 'center' ? 'selected' : ''}>Center</option>
              <option value="right" ${st.textAlign === 'right' ? 'selected' : ''}>Right</option>
            </select>
          </label>
          <label class="doc-insp-field"><span>Font</span>
            <select class="select" id="ei-s-fontFamily">
              <option value="inherit" ${(st.fontFamily || 'inherit') === 'inherit' ? 'selected' : ''}>Page Default</option>
              <option value="sans" ${st.fontFamily === 'sans' ? 'selected' : ''}>Sans</option>
              <option value="serif" ${st.fontFamily === 'serif' ? 'selected' : ''}>Serif</option>
              <option value="mono" ${st.fontFamily === 'mono' ? 'selected' : ''}>Monospace</option>
            </select>
          </label>
          <label class="doc-insp-field"><span>Text Color</span><input type="color" id="ei-s-color" value="${st.color && st.color.startsWith('#') ? st.color : '#0f172a'}" /></label>
          <label class="doc-insp-field"><span>Fill Color</span>
            <div style="display:flex;gap:4px;align-items:center;">
              <input type="color" id="ei-s-bgColor" value="${st.bgColor && st.bgColor.startsWith('#') ? st.bgColor : '#ffffff'}" style="flex:1;" />
              <button type="button" class="btn btn-ghost btn-sm" id="ei-s-bg-clear" title="Transparent" style="padding:2px 5px;font-size:10px;">None</button>
            </div>
          </label>
          <label class="doc-insp-field"><span>Border (px)</span><input type="number" class="input num" id="ei-s-borderWidth" value="${st.borderWidth || 0}" min="0" max="8" step="0.5" /></label>
          <label class="doc-insp-field"><span>Border Style</span>
            <select class="select" id="ei-s-borderStyle">
              <option value="solid" ${(st.borderStyle || 'solid') === 'solid' ? 'selected' : ''}>Solid</option>
              <option value="dashed" ${st.borderStyle === 'dashed' ? 'selected' : ''}>Dashed</option>
              <option value="dotted" ${st.borderStyle === 'dotted' ? 'selected' : ''}>Dotted</option>
              <option value="double" ${st.borderStyle === 'double' ? 'selected' : ''}>Double</option>
            </select>
          </label>
          <label class="doc-insp-field"><span>Border Color</span><input type="color" id="ei-s-borderColor" value="${st.borderColor && st.borderColor.startsWith('#') ? st.borderColor : '#cbd5e1'}" /></label>
          <label class="doc-insp-field"><span>Radius (mm)</span><input type="number" class="input num" id="ei-s-borderRadius" value="${st.borderRadius || 0}" min="0" max="40" step="0.5" /></label>
          <label class="doc-insp-field"><span>Padding (mm)</span><input type="number" class="input num" id="ei-s-padding" value="${st.padding || 0}" min="0" max="20" step="0.5" /></label>
          <label class="doc-insp-field"><span>Opacity</span><input type="number" class="input num" id="ei-s-opacity" value="${st.opacity ?? 1}" min="0.1" max="1" step="0.05" /></label>
        </div>
      </div>
    `;
  }

  // =========================================================================
  // Event Wiring: Drag-and-Drop, 8-Point Resize, Snap Guides, Save/CRUD
  // =========================================================================

  let activeKeyHandler = null;

  function wireStudioInteractions(root, ctx) {
    const tpl = studioState.working;
    const isAdmin = ctx.state.user?.role === 'admin';
    const { w: pageW, h: pageH } = effectivePageSize(tpl);
    const margins = tpl.layout?.margins || { top: 10, right: 10, bottom: 10, left: 10 };

    const markDirty = (commitHistory = true) => {
      studioState.dirty = true;
      if (commitHistory) pushHistory();
    };

    // Document type tabs
    root.querySelectorAll('[data-doc-type]').forEach((b) => {
      b.onclick = async () => {
        if (b.dataset.docType === studioState.docType) return;
        studioState.docType = b.dataset.docType;
        studioState.selectedRealRecordId = '';
        const active = getActiveTemplateForType(studioState.docType, studioState.savedTemplates);
        loadWorkingTemplate(active);
        if (studioState.docType === 'invoice') {
          try { studioState.realRecords = await ctx.api('/invoices'); } catch (_) {}
        }
        renderStudioDom(root, ctx);
      };
    });

    // Template picker
    const picker = document.getElementById('ds-template-picker');
    if (picker) {
      picker.onchange = () => {
        const val = picker.value;
        if (val.startsWith('saved:')) {
          const found = studioState.savedTemplates.find((t) => t.id === val.slice(6));
          if (found) loadWorkingTemplate(found);
        } else if (val.startsWith('preset:')) {
          const p = getPreset(val.slice(7));
          loadWorkingTemplate({ id: `preset:${p.preset_key}`, is_preset: true, is_default: true, ...deepClone(p) });
        }
        renderStudioDom(root, ctx);
      };
    }

    // Template name & default checkbox
    const nameInput = document.getElementById('ds-tpl-name');
    if (nameInput) {
      nameInput.oninput = () => {
        tpl.name = nameInput.value;
        studioState.dirty = true;
      };
    }
    const defChk = document.getElementById('ds-is-default');
    if (defChk) {
      defChk.onchange = () => {
        tpl.is_default = defChk.checked;
        studioState.dirty = true;
      };
    }

    // Gallery, Preview, Print, HTML
    document.getElementById('ds-open-gallery').onclick = () => openGalleryModal(root, ctx);
    document.getElementById('ds-toggle-preview').onclick = () => {
      studioState.previewMode = !studioState.previewMode;
      renderStudioDom(root, ctx);
    };
    document.getElementById('ds-export-html').onclick = () => downloadStandaloneHtml(tpl, getPreviewDoc(ctx), ctx);
    document.getElementById('ds-print-pdf').onclick = () => printTemplateDocument(tpl, getPreviewDoc(ctx), ctx);
    document.getElementById('ds-undo').onclick = () => undo(root, ctx);
    document.getElementById('ds-redo').onclick = () => redo(root, ctx);

    // Save / Save As New / Delete
    const saveTemplate = async (forceNew) => {
      if (!isAdmin) return;
      const body = {
        doc_type: tpl.doc_type,
        name: (tpl.name || `${getDocTypeMeta(tpl.doc_type).label} Custom`).trim(),
        description: tpl.description || '',
        preset_key: tpl.preset_key || '',
        paper_size: tpl.paper_size || 'A4',
        width_mm: Number(tpl.width_mm || 210),
        height_mm: Number(tpl.height_mm || 297),
        orientation: tpl.orientation || 'portrait',
        is_default: Boolean(tpl.is_default),
        layout: tpl.layout,
      };
      try {
        const isExisting = !forceNew && tpl.id && !String(tpl.id).startsWith('preset:');
        let saved;
        if (isExisting) {
          saved = await ctx.api(`/documents/templates/${tpl.id}`, {
            method: 'PUT',
            body: JSON.stringify(body),
          });
        } else {
          if (forceNew) body.name = `${body.name} (Copy)`;
          saved = await ctx.api('/documents/templates', {
            method: 'POST',
            body: JSON.stringify(body),
          });
        }
        await ensureTemplatesLoaded(ctx);
        loadWorkingTemplate(saved);
        ctx.toast(`Template "${saved.name}" saved${saved.is_default ? ' & set as active default' : ''}!`, 'success');
        renderStudioDom(root, ctx);
      } catch (err) {
        ctx.toast(err.message, 'error');
      }
    };

    document.getElementById('ds-save-btn')?.addEventListener('click', () => saveTemplate(false));
    document.getElementById('ds-save-copy-btn')?.addEventListener('click', () => saveTemplate(true));
    document.getElementById('ds-delete-btn')?.addEventListener('click', async () => {
      if (!confirm(`Delete template "${tpl.name}" permanently?`)) return;
      try {
        await ctx.api(`/documents/templates/${tpl.id}`, { method: 'DELETE' });
        await ensureTemplatesLoaded(ctx);
        const fallback = getActiveTemplateForType(studioState.docType, studioState.savedTemplates);
        loadWorkingTemplate(fallback);
        ctx.toast('Template deleted.');
        renderStudioDom(root, ctx);
      } catch (err) {
        ctx.toast(err.message, 'error');
      }
    });

    // Left panel tabs
    root.querySelectorAll('[data-left-tab]').forEach((b) => {
      b.onclick = () => {
        studioState.leftTab = b.dataset.leftTab;
        renderStudioDom(root, ctx);
      };
    });

    // Add block buttons
    root.querySelectorAll('[data-add-block]').forEach((b) => {
      b.onclick = () => {
        const spec = BLOCK_CATALOG.find((x) => x.type === b.dataset.addBlock);
        if (!spec) return;
        const maxZ = (tpl.layout.elements || []).reduce((m, e) => Math.max(m, e.zIndex || 0), 10);
        const bw = Math.min(spec.defaultW, Math.max(20, pageW - margins.left - margins.right));
        const bh = Math.min(spec.defaultH, Math.max(4, pageH - margins.top - margins.bottom));
        const newId = `el_${Date.now().toString(36)}_${Math.random().toString(36).slice(2, 5)}`;
        const defaultsByType = {
          text_block: { props: { text: 'Custom text · {{company_name}}' }, style: { fontSize: 9.5 } },
          badge_stamp: { props: { text: '{{status}}' }, style: { bgColor: tpl.layout.accentColor || '#0284c7', color: '#ffffff', fontWeight: '800', textAlign: 'center', borderRadius: 2 } },
          divider: { props: {}, style: { borderColor: '#64748b', borderWidth: 1, borderStyle: 'dashed' } },
          shape_box: { props: {}, style: { bgColor: '#f1f5f9', borderColor: '#cbd5e1', borderWidth: 1, borderRadius: 2 }, zIndex: 2 },
          qr_code: { props: { value: '{{company_name}}|{{doc_number}}|{{total}}', caption: 'Scan' }, style: { color: '#0f172a' } },
          barcode: { props: { value: '{{doc_number}}', showText: true }, style: { color: '#0f172a' } },
          logo: { props: { shape: 'circle', fit: 'cover' }, style: { borderRadius: 12 } },
          company_info: { props: { showName: true, showAddress: true, showPhone: true, showEmail: true, showTaxId: true }, style: { fontSize: 9 } },
          doc_header: { props: { title: getDocTypeMeta(studioState.docType).label.toUpperCase(), showNumber: true, showStatus: true }, style: { fontSize: 16, fontWeight: '800', color: tpl.layout.accentColor || '#0284c7' } },
          party_info: { props: { heading: 'BILL TO', showPhone: true, showAddress: true }, style: { fontSize: 9.5 } },
          meta_grid: { props: { showIssueDate: true, showDueDate: true }, style: { fontSize: 9 } },
          items_table: { props: { showQty: true, showUnit: true, showTotal: true }, style: { fontSize: 8.8, tableHeaderBg: tpl.layout.accentColor || '#0284c7', tableHeaderColor: '#ffffff', tableStriped: true, tableStyle: pageW <= 90 ? 'thermal' : 'modern', tableCompact: pageW <= 90 } },
          totals_box: { props: { showSubtotal: true, showDiscount: true, showTax: true, grandLabel: 'TOTAL' }, style: { fontSize: 9.5, grandBg: tpl.layout.accentColor || '#0284c7', grandColor: '#ffffff', padding: 2 } },
          payment_info: { props: { heading: 'PAYMENT DETAILS', showBank: true, showMpesa: true }, style: { fontSize: 8.5, bgColor: '#f8fafc', padding: 2.5, borderRadius: 2 } },
          signature: { props: { label: 'Authorized Signature', showImage: true, showDateLine: true }, style: { fontSize: 8.5 } },
        };
        const d = defaultsByType[spec.type] || { props: {}, style: {} };
        const el = makeEl(
          newId,
          spec.type,
          spec.label,
          Math.round(margins.left),
          Math.round(Math.min(pageH - bh - margins.bottom, margins.top + 10)),
          Math.round(bw),
          Math.round(bh),
          d.style,
          d.props,
          { zIndex: d.zIndex ?? (maxZ + 1) },
        );
        tpl.layout.elements.push(el);
        studioState.selectedId = newId;
        markDirty();
        renderStudioDom(root, ctx);
      };
    });

    // Layers panel interactions
    root.querySelectorAll('[data-select-layer]').forEach((row) => {
      row.onclick = (e) => {
        if (e.target.closest('button')) return;
        studioState.selectedId = row.dataset.selectLayer;
        renderStudioDom(root, ctx);
      };
    });
    root.querySelectorAll('[data-layer-vis]').forEach((btn) => {
      btn.onclick = () => {
        const el = tpl.layout.elements.find((e) => e.id === btn.dataset.layerVis);
        if (!el) return;
        el.visible = el.visible === false;
        markDirty();
        renderStudioDom(root, ctx);
      };
    });
    root.querySelectorAll('[data-layer-lock]').forEach((btn) => {
      btn.onclick = () => {
        const el = tpl.layout.elements.find((e) => e.id === btn.dataset.layerLock);
        if (!el) return;
        el.locked = !el.locked;
        markDirty();
        renderStudioDom(root, ctx);
      };
    });
    root.querySelectorAll('[data-layer-del]').forEach((btn) => {
      btn.onclick = () => {
        tpl.layout.elements = tpl.layout.elements.filter((e) => e.id !== btn.dataset.layerDel);
        if (studioState.selectedId === btn.dataset.layerDel) studioState.selectedId = null;
        markDirty();
        renderStudioDom(root, ctx);
      };
    });

    // Paper Size / Custom Dimensions / Orientation / Auto-fit / Grid / Zoom
    document.getElementById('ds-paper-size').onchange = (e) => {
      const key = e.target.value;
      const old = effectivePageSize(tpl);
      tpl.paper_size = key;
      if (key !== 'custom' && PAPER_SIZES[key]) {
        tpl.width_mm = PAPER_SIZES[key].w;
        tpl.height_mm = PAPER_SIZES[key].h;
        const next = effectivePageSize(tpl);
        scaleLayoutToNewPageSize(tpl, old.w, old.h, next.w, next.h);
        studioState.zoom = next.w <= 65 ? 1.65 : next.w <= 95 ? 1.35 : next.w <= 160 ? 1.05 : 0.85;
      }
      markDirty();
      renderStudioDom(root, ctx);
    };
    const updateDims = () => {
      const old = effectivePageSize(tpl);
      const nw = Math.min(600, Math.max(35, parseFloat(document.getElementById('ds-width-mm').value) || 210));
      const nh = Math.min(1200, Math.max(35, parseFloat(document.getElementById('ds-height-mm').value) || 297));
      tpl.paper_size = 'custom';
      tpl.width_mm = nw;
      tpl.height_mm = nh;
      const next = effectivePageSize(tpl);
      if (Math.abs(old.w - next.w) > 0.5 || Math.abs(old.h - next.h) > 0.5) {
        studioState.zoom = next.w <= 65 ? 1.65 : next.w <= 95 ? 1.35 : next.w <= 160 ? 1.05 : 0.85;
      }
      markDirty();
      renderStudioDom(root, ctx);
    };
    document.getElementById('ds-width-mm').onchange = updateDims;
    document.getElementById('ds-height-mm').onchange = updateDims;

    document.getElementById('ds-toggle-orient').onclick = () => {
      const old = effectivePageSize(tpl);
      tpl.orientation = tpl.orientation === 'portrait' ? 'landscape' : 'portrait';
      const next = effectivePageSize(tpl);
      scaleLayoutToNewPageSize(tpl, old.w, old.h, next.w, next.h);
      markDirty();
      renderStudioDom(root, ctx);
    };
    document.getElementById('ds-autofit-layout').onclick = () => {
      const els = tpl.layout.elements || [];
      if (!els.length) return;
      const maxX = Math.max(...els.map((e) => e.x + e.w));
      const maxY = Math.max(...els.map((e) => e.y + e.h));
      scaleLayoutToNewPageSize(tpl, Math.max(maxX, 40), Math.max(maxY, 40), pageW - margins.right, pageH - margins.bottom);
      markDirty();
      ctx.toast('Scaled all elements to fit the current paper dimensions.', 'success');
      renderStudioDom(root, ctx);
    };
    document.getElementById('ds-snap-grid').onchange = (e) => {
      studioState.snapMm = Number(e.target.value);
      renderStudioDom(root, ctx);
    };
    document.getElementById('ds-zoom-out').onclick = () => {
      studioState.zoom = Math.max(0.45, Math.round((studioState.zoom - 0.15) * 100) / 100);
      renderStudioDom(root, ctx);
    };
    document.getElementById('ds-zoom-in').onclick = () => {
      studioState.zoom = Math.min(2.4, Math.round((studioState.zoom + 0.15) * 100) / 100);
      renderStudioDom(root, ctx);
    };
    document.getElementById('ds-deselect-btn')?.addEventListener('click', () => {
      studioState.selectedId = null;
      renderStudioDom(root, ctx);
    });

    // Alignment toolbar
    root.querySelectorAll('[data-align]').forEach((btn) => {
      btn.onclick = () => {
        const el = tpl.layout.elements.find((e) => e.id === studioState.selectedId);
        if (!el) return;
        const cmd = btn.dataset.align;
        if (cmd === 'left') el.x = margins.left;
        else if (cmd === 'centerH') el.x = Math.round(((pageW - el.w) / 2) * 10) / 10;
        else if (cmd === 'right') el.x = Math.round((pageW - margins.right - el.w) * 10) / 10;
        else if (cmd === 'fullW') {
          el.x = margins.left;
          el.w = Math.max(10, Math.round((pageW - margins.left - margins.right) * 10) / 10);
        } else if (cmd === 'front') {
          el.zIndex = (tpl.layout.elements.reduce((m, x) => Math.max(m, x.zIndex || 0), 10)) + 1;
        } else if (cmd === 'back') {
          el.zIndex = Math.max(1, (el.zIndex || 10) - 2);
        } else if (cmd === 'dup') {
          const copy = deepClone(el);
          copy.id = `el_${Date.now().toString(36)}`;
          copy.label = `${el.label || el.type} Copy`;
          copy.x = Math.min(pageW - copy.w, el.x + 4);
          copy.y = Math.min(pageH - copy.h, el.y + 4);
          copy.zIndex = (el.zIndex || 10) + 1;
          tpl.layout.elements.push(copy);
          studioState.selectedId = copy.id;
        } else if (cmd === 'del') {
          tpl.layout.elements = tpl.layout.elements.filter((x) => x.id !== el.id);
          studioState.selectedId = null;
        }
        markDirty();
        renderStudioDom(root, ctx);
      };
    });

    // Canvas Pointer Drag & 8-Point Resize Engine with Magnetic Snap Guides!
    const artboard = document.getElementById('ds-artboard-host');
    if (artboard && !studioState.previewMode) {
      const sheetEl = artboard.querySelector('.doc-sheet');
      const guidesLayer = document.getElementById('doc-guides-layer');
      const pxPerMm = 3.7795275591 * studioState.zoom;

      const snapVal = (v) => {
        const g = studioState.snapMm;
        return g > 0 ? Math.round(v / g) * g : Math.round(v * 2) / 2;
      };

      const drawGuides = (vLines, hLines) => {
        if (!guidesLayer) return;
        guidesLayer.innerHTML = [
          ...vLines.map((x) => `<div class="doc-snap-v" style="left:${x}mm;"></div>`),
          ...hLines.map((y) => `<div class="doc-snap-h" style="top:${y}mm;"></div>`),
        ].join('');
      };

      sheetEl.addEventListener('pointerdown', (e) => {
        const handle = e.target.closest('[data-resize]');
        const blockNode = e.target.closest('[data-el-id]');
        if (!blockNode) {
          if (studioState.selectedId !== null) {
            studioState.selectedId = null;
            renderStudioDom(root, ctx);
          }
          return;
        }
        const elId = blockNode.dataset.elId;
        const el = tpl.layout.elements.find((x) => x.id === elId);
        if (!el) return;

        const wasSelected = studioState.selectedId === elId;
        studioState.selectedId = elId;

        if (el.locked) {
          if (!wasSelected) renderStudioDom(root, ctx);
          return;
        }

        e.preventDefault();
        studioState.isDragging = true;
        const startX = e.clientX;
        const startY = e.clientY;
        const orig = { x: el.x, y: el.y, w: el.w, h: el.h };
        const mode = handle ? handle.dataset.resize : 'move';
        let moved = false;

        // Collect magnetic alignment targets (page center, margins, sibling edges)
        const snapTargetsX = [0, margins.left, pageW / 2, pageW - margins.right, pageW];
        const snapTargetsY = [0, margins.top, pageH / 2, pageH - margins.bottom, pageH];
        tpl.layout.elements.forEach((o) => {
          if (o.id === el.id || o.visible === false) return;
          snapTargetsX.push(o.x, o.x + o.w / 2, o.x + o.w);
          snapTargetsY.push(o.y, o.y + o.h / 2, o.y + o.h);
        });

        const onMove = (mv) => {
          const dxMm = (mv.clientX - startX) / pxPerMm;
          const dyMm = (mv.clientY - startY) / pxPerMm;
          if (Math.abs(dxMm) > 0.3 || Math.abs(dyMm) > 0.3) moved = true;
          const vGuides = [];
          const hGuides = [];

          if (mode === 'move') {
            let nx = snapVal(orig.x + dxMm);
            let ny = snapVal(orig.y + dyMm);
            // Magnetic snap within 1.5mm tolerance
            const tol = 1.5;
            for (const tx of snapTargetsX) {
              if (Math.abs(nx - tx) <= tol) { nx = tx; vGuides.push(tx); break; }
              if (Math.abs(nx + orig.w / 2 - tx) <= tol) { nx = tx - orig.w / 2; vGuides.push(tx); break; }
              if (Math.abs(nx + orig.w - tx) <= tol) { nx = tx - orig.w; vGuides.push(tx); break; }
            }
            for (const ty of snapTargetsY) {
              if (Math.abs(ny - ty) <= tol) { ny = ty; hGuides.push(ty); break; }
              if (Math.abs(ny + orig.h / 2 - ty) <= tol) { ny = ty - orig.h / 2; hGuides.push(ty); break; }
              if (Math.abs(ny + orig.h - ty) <= tol) { ny = ty - orig.h; hGuides.push(ty); break; }
            }
            el.x = Math.round(Math.max(-orig.w + 4, Math.min(pageW - 4, nx)) * 10) / 10;
            el.y = Math.round(Math.max(-orig.h + 4, Math.min(pageH - 4, ny)) * 10) / 10;
          } else {
            let nx = orig.x;
            let ny = orig.y;
            let nw = orig.w;
            let nh = orig.h;
            if (mode.includes('e')) nw = Math.max(4, snapVal(orig.w + dxMm));
            if (mode.includes('s')) nh = Math.max(2, snapVal(orig.h + dyMm));
            if (mode.includes('w')) {
              const candX = snapVal(orig.x + dxMm);
              const candW = orig.w - (candX - orig.x);
              if (candW >= 4) { nx = candX; nw = candW; }
            }
            if (mode.includes('n')) {
              const candY = snapVal(orig.y + dyMm);
              const candH = orig.h - (candY - orig.y);
              if (candH >= 2) { ny = candY; nh = candH; }
            }
            el.x = Math.round(nx * 10) / 10;
            el.y = Math.round(ny * 10) / 10;
            el.w = Math.round(nw * 10) / 10;
            el.h = Math.round(nh * 10) / 10;
          }

          blockNode.style.left = `${el.x}mm`;
          blockNode.style.top = `${el.y}mm`;
          blockNode.style.width = `${el.w}mm`;
          blockNode.style.height = `${el.h}mm`;
          const tag = blockNode.querySelector('.doc-el-tag');
          if (tag) {
            tag.textContent = mode === 'move'
              ? `${el.label || el.type} · ${el.x}, ${el.y} mm`
              : `${el.w} × ${el.h} mm`;
          }
          drawGuides(vGuides, hGuides);
        };

        const onUp = () => {
          window.removeEventListener('pointermove', onMove);
          window.removeEventListener('pointerup', onUp);
          studioState.isDragging = false;
          drawGuides([], []);
          if (moved) markDirty(true);
          renderStudioDom(root, ctx);
        };

        window.addEventListener('pointermove', onMove);
        window.addEventListener('pointerup', onUp);
      });

      // Double-click focuses text editor in inspector
      sheetEl.addEventListener('dblclick', (e) => {
        const blockNode = e.target.closest('[data-el-id]');
        if (!blockNode) return;
        studioState.selectedId = blockNode.dataset.elId;
        renderStudioDom(root, ctx);
        setTimeout(() => {
          const focusable = document.getElementById('ei-prop-text') || document.getElementById('ei-prop-title') || document.getElementById('ei-prop-heading');
          if (focusable) focusable.focus();
        }, 30);
      });
    }

    // Keyboard shortcuts (Arrow nudge, Delete, Undo/Redo, Duplicate)
    if (activeKeyHandler) window.removeEventListener('keydown', activeKeyHandler);
    activeKeyHandler = (e) => {
      if (ctx.state.route !== 'doc_studio') return;
      const tag = document.activeElement?.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'z') {
        e.preventDefault();
        if (e.shiftKey) redo(root, ctx); else undo(root, ctx);
        return;
      }
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'y') {
        e.preventDefault();
        redo(root, ctx);
        return;
      }
      const el = tpl.layout.elements.find((x) => x.id === studioState.selectedId);
      if (!el) return;
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'd') {
        e.preventDefault();
        root.querySelector('[data-align="dup"]')?.click();
        return;
      }
      if (e.key === 'Escape') {
        studioState.selectedId = null;
        renderStudioDom(root, ctx);
        return;
      }
      if ((e.key === 'Delete' || e.key === 'Backspace') && !el.locked) {
        e.preventDefault();
        tpl.layout.elements = tpl.layout.elements.filter((x) => x.id !== el.id);
        studioState.selectedId = null;
        markDirty();
        renderStudioDom(root, ctx);
        return;
      }
      if (!el.locked && ['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight'].includes(e.key)) {
        e.preventDefault();
        const step = e.shiftKey ? 5 : 1;
        if (e.key === 'ArrowLeft') el.x = Math.round((el.x - step) * 10) / 10;
        if (e.key === 'ArrowRight') el.x = Math.round((el.x + step) * 10) / 10;
        if (e.key === 'ArrowUp') el.y = Math.round((el.y - step) * 10) / 10;
        if (e.key === 'ArrowDown') el.y = Math.round((el.y + step) * 10) / 10;
        markDirty();
        renderStudioDom(root, ctx);
      }
    };
    window.addEventListener('keydown', activeKeyHandler);

    // Wire Right Inspector Controls
    const selectedEl = tpl.layout.elements.find((e) => e.id === studioState.selectedId);
    if (!selectedEl) {
      // Page inspector
      const bindP = (id, fn) => {
        const n = document.getElementById(id);
        if (n) n.onchange = () => { fn(n); markDirty(); renderStudioDom(root, ctx); };
      };
      bindP('pi-accent', (n) => { tpl.layout.accentColor = n.value; });
      bindP('pi-bg', (n) => { tpl.layout.bgColor = n.value; });
      bindP('pi-font', (n) => { tpl.layout.fontFamily = n.value; });
      bindP('pi-fontsize', (n) => { tpl.layout.baseFontSize = parseFloat(n.value) || 9.5; });
      bindP('pi-border', (n) => { tpl.layout.pageBorder = n.value === '1'; });
      bindP('pi-mt', (n) => { tpl.layout.margins.top = Math.max(0, parseFloat(n.value) || 0); });
      bindP('pi-mr', (n) => { tpl.layout.margins.right = Math.max(0, parseFloat(n.value) || 0); });
      bindP('pi-mb', (n) => { tpl.layout.margins.bottom = Math.max(0, parseFloat(n.value) || 0); });
      bindP('pi-ml', (n) => { tpl.layout.margins.left = Math.max(0, parseFloat(n.value) || 0); });
      bindP('pi-wm-en', (n) => { tpl.layout.watermark.enabled = n.checked; });
      bindP('pi-wm-auto', (n) => { tpl.layout.watermark.autoStatus = n.checked; });
      bindP('pi-wm-text', (n) => { tpl.layout.watermark.text = n.value; });
      bindP('pi-wm-op', (n) => { tpl.layout.watermark.opacity = Math.min(0.4, Math.max(0.02, parseFloat(n.value) || 0.08)); });
      bindP('pi-wm-ang', (n) => { tpl.layout.watermark.angle = parseFloat(n.value) || -30; });
      const realRecSel = document.getElementById('pi-real-rec');
      if (realRecSel) {
        realRecSel.onchange = () => {
          studioState.selectedRealRecordId = realRecSel.value;
          renderStudioDom(root, ctx);
        };
      }
    } else {
      // Selected element inspector
      const bindE = (id, fn, ev = 'onchange') => {
        const n = document.getElementById(id);
        if (n) n[ev] = () => { fn(n); markDirty(); renderStudioDom(root, ctx); };
      };
      bindE('ei-label', (n) => { selectedEl.label = n.value; });
      bindE('ei-x', (n) => { selectedEl.x = parseFloat(n.value) || 0; });
      bindE('ei-y', (n) => { selectedEl.y = parseFloat(n.value) || 0; });
      bindE('ei-w', (n) => { selectedEl.w = Math.max(4, parseFloat(n.value) || 10); });
      bindE('ei-h', (n) => { selectedEl.h = Math.max(2, parseFloat(n.value) || 4); });
      bindE('ei-z', (n) => { selectedEl.zIndex = parseInt(n.value, 10) || 10; });
      bindE('ei-rot', (n) => { selectedEl.rotate = parseFloat(n.value) || 0; });
      bindE('ei-vis', (n) => { selectedEl.visible = n.checked; });
      bindE('ei-lock', (n) => { selectedEl.locked = n.checked; });

      // Style inputs
      bindE('ei-s-fontSize', (n) => { selectedEl.style.fontSize = parseFloat(n.value) || 9.5; });
      bindE('ei-s-fontWeight', (n) => { selectedEl.style.fontWeight = n.value; });
      bindE('ei-s-textAlign', (n) => { selectedEl.style.textAlign = n.value; });
      bindE('ei-s-fontFamily', (n) => { selectedEl.style.fontFamily = n.value; });
      bindE('ei-s-color', (n) => { selectedEl.style.color = n.value; });
      bindE('ei-s-bgColor', (n) => { selectedEl.style.bgColor = n.value; });
      document.getElementById('ei-s-bg-clear')?.addEventListener('click', () => {
        selectedEl.style.bgColor = 'transparent';
        markDirty();
        renderStudioDom(root, ctx);
      });
      bindE('ei-s-borderWidth', (n) => { selectedEl.style.borderWidth = parseFloat(n.value) || 0; });
      bindE('ei-s-borderStyle', (n) => { selectedEl.style.borderStyle = n.value; });
      bindE('ei-s-borderColor', (n) => { selectedEl.style.borderColor = n.value; });
      bindE('ei-s-borderRadius', (n) => { selectedEl.style.borderRadius = parseFloat(n.value) || 0; });
      bindE('ei-s-padding', (n) => { selectedEl.style.padding = parseFloat(n.value) || 0; });
      bindE('ei-s-opacity', (n) => { selectedEl.style.opacity = Math.min(1, Math.max(0.1, parseFloat(n.value) || 1)); });

      // Block-specific style & prop controls
      bindE('ei-style-tableStyle', (n) => { selectedEl.style.tableStyle = n.value; });
      bindE('ei-style-tableHeaderBg', (n) => { selectedEl.style.tableHeaderBg = n.value; });
      bindE('ei-style-tableHeaderColor', (n) => { selectedEl.style.tableHeaderColor = n.value; });
      bindE('ei-style-grandBg', (n) => { selectedEl.style.grandBg = n.value; });
      bindE('ei-style-grandColor', (n) => { selectedEl.style.grandColor = n.value; });

      bindE('ei-prop-text', (n) => { selectedEl.props.text = n.value; });
      bindE('ei-prop-title', (n) => { selectedEl.props.title = n.value; });
      bindE('ei-prop-heading', (n) => { selectedEl.props.heading = n.value; });
      bindE('ei-prop-grandLabel', (n) => { selectedEl.props.grandLabel = n.value; });
      bindE('ei-prop-value', (n) => { selectedEl.props.value = n.value; });
      bindE('ei-prop-caption', (n) => { selectedEl.props.caption = n.value; });
      bindE('ei-prop-shape', (n) => { selectedEl.props.shape = n.value; });
      bindE('ei-prop-fit', (n) => { selectedEl.props.fit = n.value; });
      bindE('ei-prop-label', (n) => { selectedEl.props.label = n.value; });

      root.querySelectorAll('[data-prop-bool]').forEach((cb) => {
        cb.onchange = () => {
          selectedEl.props[cb.dataset.propBool] = cb.checked;
          markDirty();
          renderStudioDom(root, ctx);
        };
      });
      root.querySelectorAll('[data-style-bool]').forEach((cb) => {
        cb.onchange = () => {
          selectedEl.style[cb.dataset.styleBool] = cb.checked;
          markDirty();
          renderStudioDom(root, ctx);
        };
      });
      root.querySelectorAll('[data-insert-tag]').forEach((chip) => {
        chip.onclick = () => {
          const ta = document.getElementById('ei-prop-text');
          if (!ta) return;
          const tag = chip.dataset.insertTag;
          const pos = ta.selectionStart ?? ta.value.length;
          ta.value = ta.value.slice(0, pos) + tag + ta.value.slice(pos);
          selectedEl.props.text = ta.value;
          markDirty();
          renderStudioDom(root, ctx);
        };
      });
    }
  }

  function isInteracting() {
    return studioState.isDragging || studioState.dirty;
  }

  function openForDocType(docType) {
    if (DOC_TYPES.some((d) => d.id === docType)) {
      studioState.docType = docType;
      studioState.working = null;
    }
  }

  window.BizzyDocStudio = {
    PAPER_SIZES,
    DOC_TYPES,
    BUILTIN_PRESETS,
    render,
    openDocumentPrintModal,
    printTemplateDocument,
    renderDocumentSheetHtml,
    getActiveTemplateForType,
    setSavedTemplates,
    ensureTemplatesLoaded,
    openForDocType,
    isInteracting,
  };
})();
