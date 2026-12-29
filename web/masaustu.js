// Masaüstündeki widget'lar: diziliş, taşıma ve boyutlandırma. Widget'ların kendisi widgets.js'ten gelir.
(function () {
  'use strict';
  var P = window.DeckPanel, W = window.DeckWidgets;
  var GAP = 12, NEAR = 10, MINW = 180, MINH = 96;
  var SIZE = { saat: [300, 120], hava: [300, 120], muzik: [300, 130], sistem: [300, 140], obs: [300, 120], not: [300, 130], liste: [300, 160], pano: [300, 210], gun: [300, 170], dosya: [300, 240], baslat: [300, 200], ses: [300, 220] };
  var body = document.body, stage = document.getElementById('stage'), tools = document.getElementById('tools'), picks = document.getElementById('picks');
  var state = null, slabs = {}, held = null, last = null, sent = '', choosing = false, running = '', toastTimer = null;

  function call(data, done) { P.call('POST', '/api/masa', data, function (status, d) { if (status !== 200) P.note(d.error || 'Kaydedilemedi.'); if (done) done(); }); }
  function each(f) { Object.keys(state.names).forEach(function (id) { if (state.items[id].on) f(id, state.items[id]); }); }
  function meets(a, b, gap) { return a.x < b.x + b.w + gap && b.x < a.x + a.w + gap && a.y < b.y + b.h + gap && b.y < a.y + a.h + gap; }

  // Kısa haber, en son dokunulan widget'ın üstünde çıkar.
  P.note = function (text) {
    var at = last && slabs[last] || slabs[Object.keys(slabs)[0]], old = document.querySelector('.toast');
    clearTimeout(toastTimer);
    if (old) old.parentNode.removeChild(old);
    if (!text || !at) return;
    var t = document.createElement('div');
    t.className = 'toast'; t.setAttribute('role', 'status'); t.textContent = text;
    at.root.appendChild(t);
    toastTimer = setTimeout(function () { if (t.parentNode) t.parentNode.removeChild(t); }, 2500);
  };

  function screenOf(r) {
    var x = r.x + r.w / 2, y = r.y + r.h / 2, best = null, near = Infinity;
    state.screens.forEach(function (s) {
      var dx = Math.max(s[0] - x, 0, x - s[0] - s[2]), dy = Math.max(s[1] - y, 0, y - s[1] - s[3]), d = dx * dx + dy * dy;
      if (d < near) { near = d; best = s; }
    });
    return best;
  }
  // Ekranı çıkarılmış veya küçülmüş widget en yakın ekrana döner; kayıttaki yeri değişmez.
  function inside(r) {
    var s = screenOf(r);
    if (!s) return r;
    r.w = Math.min(r.w, s[2]); r.h = Math.min(r.h, s[3]);
    r.x = Math.max(s[0], Math.min(r.x, s[0] + s[2] - r.w)); r.y = Math.max(s[1], Math.min(r.y, s[1] + s[3] - r.h));
    return r;
  }
  function mainScreen() {
    var m = state.main;
    return state.screens.filter(function (s) { return Math.abs(s[0] - m[0]) < 1 && Math.abs(s[1] - m[1]) < 1; })[0] || state.screens[0];
  }

  // Yeri seçilmemiş widget'lar asıl ekranın sağ kenarına, boş yerlere dizilir.
  function arrange() {
    var placed = [], out = {}, main = mainScreen();
    if (!main) return out;
    function size(id, i) { return { w: i.w || SIZE[id][0], h: i.h || SIZE[id][1] }; }
    each(function (id, i) {
      if (i.x == null || i.y == null) return;
      var s = size(id, i);
      placed.push(out[id] = inside({ x: state.main[0] + i.x, y: state.main[1] + i.y, w: s.w, h: s.h }));
    });
    each(function (id, i) {
      if (out[id]) return;
      var s = size(id, i), r = { x: main[0] + main[2] - GAP - s.w, y: main[1] + GAP, w: s.w, h: s.h };
      function hit() { return placed.filter(function (p) { return meets(r, p, GAP - 1); })[0]; }
      for (var n = 0, p; n < 200 && (p = hit()); n++) {
        r.y = p.y + p.h + GAP;
        if (r.y + r.h > main[1] + main[3]) { r.y = main[1] + GAP; r.x -= s.w + GAP; }
      }
      placed.push(out[id] = inside(r));
    });
    return out;
  }

  function put(slab) {
    var r = slab.rect, s = slab.root.style, box = slab.widget.root;
    s.left = r.x + 'px'; s.top = r.y + 'px'; s.width = r.w + 'px'; s.height = r.h + 'px';
    slab.widget.fit(box.clientWidth, box.clientHeight);
  }

  // Şehir yokken hava widget'ının yerinde şehir seçimi durur.
  function cityPicker() {
    var box = document.createElement('div');
    box.className = 'widget w-sehir';
    function show(text, list) {
      box.innerHTML = '';
      var t = document.createElement('div');
      t.className = 'soft'; t.textContent = text;
      box.appendChild(t);
      list.forEach(function (i) {
        var c = document.createElement('button');
        c.type = 'button'; c.textContent = i[0];
        c.addEventListener('click', i[1], false);
        box.appendChild(c);
      });
    }
    function find() {
      W.ask('Hangi şehir?', 'Şehir adı', function (name) {
        show('Aranıyor…', []);
        P.call('POST', '/api/city', { name: name }, function (status, d) {
          var again = ['Yeniden ara', find];
          if (status !== 200) return show(d.error || 'Şehir aranamadı.', [again]);
          if (!d.cities.length) return show('Bu adla şehir bulunamadı.', [again]);
          show('Hangisi?', d.cities.map(function (c) { return [c.name + (c.detail ? ', ' + c.detail : ''), function () { choosing = false; call({ city: c.option }); }]; }).concat([again]));
        });
      });
    }
    show('Hava durumu. Open-Meteo sitesine yalnızca şehrin konumu gider.', [['Şehir seç', find]]);
    return { root: box, w: {}, fit: function () {} };
  }

  function build(id) {
    var root = document.createElement('div'), shade = document.createElement('div'), grip = document.createElement('div'), off = document.createElement('button');
    var b = { widget: id, id: '', option: id === 'ses' ? 'hepsi' : '' };
    if (id === 'hava' && state.city) { b.id = state.city.id; b.option = state.city.option; }
    var widget = id === 'hava' && !b.option ? cityPicker() : W.make(b);
    root.className = 'slab'; root.setAttribute('data-id', id);
    shade.className = 'shade'; grip.className = 'grip'; off.className = 'off';
    off.type = 'button'; off.textContent = '×'; off.setAttribute('aria-label', state.names[id] + ' widget\'ını kapat');
    [widget.root, shade, grip, off].forEach(function (e) { root.appendChild(e); });
    root.addEventListener('pointerdown', function () {
      last = id;
      var ask = document.getElementById('ask');
      if (ask.parentNode !== root) root.appendChild(ask); // yazı sorusu widget'ın içinde açılır
    }, true);
    shade.addEventListener('pointerdown', function (e) { grab(e, id, false); }, false);
    grip.addEventListener('pointerdown', function (e) { grab(e, id, true); }, false);
    off.addEventListener('click', function () { flip(id); }, false);
    stage.appendChild(root);
    return { root: root, widget: widget, rect: null };
  }

  function draw() {
    var rects = arrange(), key = JSON.stringify(state.city);
    Object.keys(slabs).forEach(function (id) {
      if (rects[id] && (id !== 'hava' || slabs[id].key === key)) return;
      if (slabs[id].root.contains(document.getElementById('ask'))) { document.getElementById('ask').hidden = true; body.appendChild(document.getElementById('ask')); }
      stage.removeChild(slabs[id].root); delete slabs[id];
    });
    each(function (id) {
      if (!rects[id]) return;
      if (!slabs[id]) { slabs[id] = build(id); slabs[id].key = key; }
      slabs[id].rect = rects[id];
      put(slabs[id]);
    });
    var list = Object.keys(slabs), now = list.join() + key;
    if (now !== running) { running = now; W.use(list.map(function (id) { return slabs[id].widget; })); }
    body.className = state.editing ? 'editing' : '';
    tools.hidden = !state.editing;
    if (state.editing) drawTools();
    region();
  }

  function region() {
    var list = Object.keys(slabs).map(function (id) { var r = slabs[id].rect; return [r.x, r.y, r.w + 4, r.h + 4]; }), key = JSON.stringify(list) + state.editing;
    if (key === sent) return;
    sent = key;
    P.call('POST', '/api/masa', { region: list }, function (status) { if (status !== 200) sent = ''; });
  }

  function drawTools() {
    var m = mainScreen();
    picks.innerHTML = '';
    Object.keys(state.names).forEach(function (id) {
      var c = document.createElement('button');
      c.type = 'button'; c.className = state.items[id].on ? 'on' : ''; c.textContent = state.names[id];
      c.setAttribute('aria-pressed', String(state.items[id].on));
      c.addEventListener('click', function () { flip(id); }, false);
      picks.appendChild(c);
    });
    if (state.items.hava.on && state.city) {
      var other = document.createElement('button');
      other.type = 'button'; other.textContent = 'Şehri değiştir';
      other.addEventListener('click', function () { choosing = true; state.city = null; finish(); }, false);
      picks.appendChild(other);
    }
    tools.style.left = Math.round(m[0] + (m[2] - 460) / 2) + 'px';
    tools.style.top = Math.round(m[1] + Math.max(12, (m[3] - tools.offsetHeight) / 2)) + 'px';
  }

  function record() {
    each(function (id, i) { var r = slabs[id] && slabs[id].rect; if (r) { i.x = Math.round(r.x - state.main[0]); i.y = Math.round(r.y - state.main[1]); i.w = Math.round(r.w); i.h = Math.round(r.h); } });
  }
  function flip(id) { state.items[id].on = !state.items[id].on; draw(); call({ items: state.items }); }

  // Ekran kenarına ve komşu widget'lara yaklaşınca hizalanır.
  function snap(id, r, sizing) {
    var s = screenOf(r), xs = [s[0], s[0] + GAP, s[0] + s[2] - GAP, s[0] + s[2]], ys = [s[1], s[1] + GAP, s[1] + s[3] - GAP, s[1] + s[3]];
    Object.keys(slabs).forEach(function (o) {
      var q = slabs[o].rect;
      if (o === id || !meets(r, q, 60)) return;
      xs.push(q.x, q.x + q.w, q.x - GAP, q.x + q.w + GAP); ys.push(q.y, q.y + q.h, q.y - GAP, q.y + q.h + GAP);
    });
    function pull(list, edges) {
      var best = 0, near = NEAR + 1;
      list.forEach(function (v) { edges.forEach(function (e) { var d = v - e; if (Math.abs(d) < near) { near = Math.abs(d); best = d; } }); });
      return best;
    }
    if (sizing) { r.w += pull(xs, [r.x + r.w]); r.h += pull(ys, [r.y + r.h]); }
    else { r.x += pull(xs, [r.x, r.x + r.w]); r.y += pull(ys, [r.y, r.y + r.h]); }
  }

  function grab(e, id, sizing) {
    if (!state.editing || held || e.button) return;
    e.preventDefault();
    var slab = slabs[id], from = slab.rect, target = e.currentTarget, x = e.clientX, y = e.clientY, moved = false;
    held = id;
    slab.root.className = 'slab held';
    try { target.setPointerCapture(e.pointerId); } catch (err) {}
    function move(m) {
      var dx = m.clientX - x, dy = m.clientY - y, r;
      if (!moved && Math.abs(dx) + Math.abs(dy) < 3) return;
      moved = true;
      if (sizing) r = { x: from.x, y: from.y, w: Math.max(MINW, Math.min(1000, from.w + dx)), h: Math.max(MINH, Math.min(1000, from.h + dy)) };
      else r = { x: from.x + dx, y: from.y + dy, w: from.w, h: from.h };
      if (!m.altKey) snap(id, r, sizing); // Alt basılıyken serbest
      if (sizing) { r.w = Math.max(MINW, r.w); r.h = Math.max(MINH, r.h); }
      slab.rect = inside(r);
      put(slab);
    }
    function up() {
      ['pointermove', 'pointerup', 'pointercancel'].forEach(function (t, i) { target.removeEventListener(t, i ? up : move, false); });
      held = null;
      slab.root.className = 'slab';
      if (!moved) return;
      record(); region();
      call({ items: state.items });
    }
    target.addEventListener('pointermove', move, false);
    target.addEventListener('pointerup', up, false);
    target.addEventListener('pointercancel', up, false);
  }

  function finish() { if (!state || !state.editing || held) return; record(); state.editing = false; draw(); call({ items: state.items, done: true }); }
  document.getElementById('done').addEventListener('click', finish, false);
  document.getElementById('reset').addEventListener('click', function () {
    each(function (id, i) { i.x = i.y = i.w = i.h = null; });
    draw(); call({ items: state.items });
  }, false);
  document.addEventListener('keydown', function (e) { if (e.key === 'Escape') finish(); }, false);
  document.addEventListener('dragstart', function (e) { e.preventDefault(); }, false);

  var asking = false, again = false;
  function refresh() {
    if (asking) { again = true; return; }
    asking = true;
    P.call('GET', '/api/masa', null, function (status, d) {
      asking = false;
      if (status !== 200) return setTimeout(refresh, 2000);
      if (!held) { if (choosing) d.city = null; state = d; P.setLook(d.look); draw(); } // sürüklenen widget elden kaçmasın
      if (again) { again = false; refresh(); }
    });
  }
  // Tema değişince yazı boyları değişebilir; stil inince yeniden sığdırılır.
  document.addEventListener('load', function (e) { if (e.target.tagName === 'LINK' && state) Object.keys(slabs).forEach(function (id) { put(slabs[id]); }); }, true);
  window.DeckMasa = { refresh: refresh };
  refresh();
})();
