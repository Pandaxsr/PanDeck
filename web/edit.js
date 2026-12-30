// Tuş düzenleme ekranı. app.js gibi ES5 ile yazıldı.
(function () {
  'use strict';
  var P = window.DeckPanel;
  function $(id) { return document.getElementById(id); }
  var grid = $('editGrid'), bar = $('editBar'), top = $('editTop'), tabs = $('editTabs'), sheet = $('sheet');
  var data = null, saving = false, at = 0, box = null;

  var MEDIA = {
    Media_Play_Pause: ['Oynat / Duraklat', 'play'], Media_Next: ['Sonraki', 'next'], Media_Prev: ['Önceki', 'prev'],
    Media_Stop: ['Durdur', ''], Volume_Up: ['Ses aç', 'volume-up'], Volume_Down: ['Ses kıs', 'volume-down'], Volume_Mute: ['Sesi kapat', 'mute']
  };
  var OBS = {
    scene: ['Sahneye geç', 'scene'], record: ['Kayıt', 'record'], 'record-pause': ['Kaydı duraklat', 'pause'], stream: ['Canlı yayın', 'stream'], replay: ['Son anları kaydet', 'replay'], source: ['Kaynağı göster / gizle', 'eye'], mic: ['Mikrofon', 'mic']
  };
  var KEYNAMES = { Enter: 'Enter', Space: 'Boşluk', Esc: 'Esc', Up: 'Yukarı ok', Down: 'Aşağı ok', Left: 'Sol ok', Right: 'Sağ ok', PgUp: 'Page Up', PgDn: 'Page Down', PrintScreen: 'Print Screen' };
  var MODS = [['^', 'Ctrl'], ['+', 'Shift'], ['!', 'Alt'], ['#', 'Windows']];
  var NAMES = { 'obs64.exe': 'OBS Studio', 'chrome.exe': 'Google Chrome', 'msedge.exe': 'Microsoft Edge', 'explorer.exe': 'Dosya Gezgini', 'brave.exe': 'Brave', 'code.exe': 'VS Code', 'ms-teams.exe': 'Teams',
    'chrome.exe|msedge.exe|brave.exe|firefox.exe|opera.exe': 'Tarayıcılar' };
  function program(n) { return NAMES[n.toLowerCase()] || n.split('|')[0].replace(/\.exe$/i, ''); }
  var KINDS = [['app', 'Uygulama'], ['web', 'Web sitesi'], ['keys', 'Kısayol'], ['media', 'Medya'], ['obs', 'OBS'], ['pc', 'Bilgisayar bilgisi'], ['mic', 'Mikrofon'], ['mute', 'Program sesi'], ['share', 'Ekran paylaş'], ['output', 'Ses çıkışı'], ['layout', 'Ekran düzeni'], ['jog', 'Kurgu tekerleği'], ['steps', 'Sıralı işler'], ['page', 'Sayfaya git'], ['power', 'Güç']];
  // Sıralı işin bir adımında yapılabilecekler.
  var STEPS = [['app', 'Uygulama'], ['web', 'Web sitesi'], ['keys', 'Kısayol'], ['media', 'Medya'], ['obs', 'OBS'], ['mic', 'Mikrofon'], ['mute', 'Program sesi'], ['share', 'Ekran paylaş'], ['output', 'Ses çıkışı'], ['layout', 'Ekran düzeni'], ['wait', 'Bekle']];
  // Ekran düzeninde bir pencerenin yeri: ekranın yüzdesi olarak sol, üst, en, boy.
  var PLACES = [['0,0,100,100', 'Tam ekran'], ['0,0,50,100', 'Sol yarı'], ['50,0,50,100', 'Sağ yarı'], ['0,0,100,50', 'Üst yarı'], ['0,50,100,50', 'Alt yarı'],
    ['0,0,50,50', 'Sol üst'], ['50,0,50,50', 'Sağ üst'], ['0,50,50,50', 'Sol alt'], ['50,50,50,50', 'Sağ alt'],
    ['0,0,33,100', 'Sol üçte bir'], ['33,0,34,100', 'Orta üçte bir'], ['67,0,33,100', 'Sağ üçte bir'], ['0,0,67,100', 'Sol üçte iki'], ['33,0,67,100', 'Sağ üçte iki']];
  var MAX_SPOTS = 10, MAX_STEPS = 12, WAITS = ['0.5', '1', '2', '3', '5', '10', '15', '30', '60'];
  var COLORS = [['', 'Otomatik'], ['gri', 'Gri'], ['kirmizi', 'Kırmızı'], ['turuncu', 'Turuncu'], ['sari', 'Sarı'], ['yesil', 'Yeşil'], ['turkuaz', 'Turkuaz'], ['mavi', 'Mavi'], ['mor', 'Mor'], ['pembe', 'Pembe']];

  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text != null) e.appendChild(document.createTextNode(text));
    if (tag === 'button') e.type = 'button';
    return e;
  }
  function svg(name) { return '<svg viewBox="0 0 24 24" aria-hidden="true">' + P.icons[name] + '</svg>'; }
  function known(name) { return !!name && P.icons.hasOwnProperty(name); }

  // ---------- Izgara ----------
  // done: kurulumdan sonra ekran, açık bölüm kapanmadan yenilenir.
  function open(done) {
    if (typeof done !== 'function') done = null;
    if (!done) P.note('Tuşlar hazırlanıyor…', true);
    P.call('GET', '/api/edit', null, function (status, d) {
      if (status === 401) return P.showPair();
      if (status !== 200) return P.note('Bilgisayara ulaşılamıyor.');
      data = d;
      P.setLook(d.look);
      at = Math.min(done ? at : P.page(), d.pages.length - 1);
      P.pause(true);
      grid.hidden = bar.hidden = top.hidden = false;
      draw();
      if (done) return done();
      P.note('Ayarı için dokun, yeri için sürükle, boyutu için köşesinden çek.');
    });
  }

  function close() {
    data = null;
    grid.hidden = bar.hidden = top.hidden = sheet.hidden = true;
  }

  function page() { return data.pages[at]; }

  function draw() {
    var list = page().buttons;
    var live = [];
    grid.innerHTML = '';
    for (var i = 0; i < list.length; i++) grid.appendChild(tile(list[i], i, live));
    window.DeckWidgets.use(live);
    P.drawTabs(tabs, data.pages, at, function (n) { if (n === at) pageSheet(at); else { at = n; draw(); } });
    var add = el('button', 'add', '+ Sayfa');
    add.addEventListener('click', function () { pageSheet(null); }, false);
    tabs.appendChild(add);
    $('colText').innerHTML = '';
    $('colText').appendChild(document.createTextNode(page().columns + ' sütun'));
    P.place(grid, page().columns);
  }

  function tile(b, index, live) {
    var slot = el('div'), key = el('button', 'key'), size = el('div', 'size');
    P.sized(slot, b);
    if (b.kind === 'widget' && window.DeckWidgets.kinds[b.value]) {
      // Widget düzenlerken de canlıdır, ama dokunuş içine gitmez.
      var w = window.DeckWidgets.make({ id: b.id, widget: b.value, option: b.option });
      w.root.className += ' still';
      key = el('div', 'hold');
      key.setAttribute('role', 'button'); key.setAttribute('tabindex', '0'); key.setAttribute('aria-label', b.label);
      key.appendChild(w.root);
      if (b.value === 'bosluk') key.appendChild(el('span', 'gap', 'Boşluk'));
      slot.deckFit = function () { w.fit(w.root.clientWidth, w.root.clientHeight); };
      live.push(w);
    } else P.face(key, b);
    slot.appendChild(key); slot.appendChild(size);
    drag(slot, key, index);
    resize(slot, size, index);
    return slot;
  }

  function point(e) { var t = e.touches && e.touches[0]; return t ? { x: t.clientX, y: t.clientY } : { x: e.clientX, y: e.clientY }; }

  // Sağ alt köşeden çekince kutu hücre hücre büyür; bırakınca kaydedilir.
  function resize(slot, handle, index) {
    var from = null, moved = false;
    function move(e) {
      if (!from) return;
      e.preventDefault(); e.stopPropagation();
      var p = point(e), b = page().buttons[index], min = b.kind === 'widget' ? window.DeckWidgets.kinds[b.value].min : [1, 1];
      if (Math.abs(p.x - from.x) + Math.abs(p.y - from.y) > 8) moved = true;
      var w = Math.max(min[0], Math.min(MAX[0], page().columns, Math.round(from.w + (p.x - from.x) / from.cell[0]))), h = Math.max(min[1], Math.min(MAX[1], Math.round(from.h + (p.y - from.y) / from.cell[1])));
      w = Math.max(w, min[0]);
      if (w === slot.deckW && h === slot.deckH) return;
      slot.deckW = w; slot.deckH = h;
      P.place(grid, page().columns);
    }
    function stop() { from = null; document.removeEventListener('mousemove', move, false); document.removeEventListener('mouseup', end, false); slot.className = 'slot'; }
    function end(e) {
      if (!from) return;
      e.preventDefault(); e.stopPropagation();
      stop();
      if (!moved) return edit(index);
      var pages = copy(), b = pages[at].buttons[index];
      if (b.w === slot.deckW && b.h === slot.deckH) return draw();
      pages[at].buttons[index] = mix(b, { w: slot.deckW, h: slot.deckH });
      save(pages, at);
    }
    function start(e) {
      if (from || saving) return;
      e.preventDefault(); e.stopPropagation();
      var p = point(e);
      from = { x: p.x, y: p.y, w: slot.deckAt[2], h: slot.deckH, cell: slot.deckCell }; moved = false;
      slot.className = 'slot sizing';
      if (e.type === 'mousedown') { document.addEventListener('mousemove', move, false); document.addEventListener('mouseup', end, false); }
    }
    handle.addEventListener('touchstart', start, false);
    handle.addEventListener('touchmove', move, false);
    handle.addEventListener('touchend', end, false);
    handle.addEventListener('touchcancel', function () { stop(); draw(); }, false);
    handle.addEventListener('mousedown', start, false);
  }

  function slotAt(x, y) {
    for (var i = 0; i < grid.children.length; i++) {
      var s = grid.children[i];
      if (s.className.indexOf('dragged') >= 0) continue;
      var r = s.getBoundingClientRect();
      if (x >= r.left && x < r.right && y >= r.top && y < r.bottom) return i;
    }
    return -1;
  }

  function drag(slot, key, index) {
    var from = null, moving = false, target = -1;
    function mark(i) {
      if (target >= 0 && grid.children[target]) grid.children[target].className = 'slot';
      target = i;
      if (i >= 0) grid.children[i].className = 'slot target';
    }
    function move(e) {
      if (!from) return;
      e.preventDefault();
      var p = point(e), dx = p.x - from.x, dy = p.y - from.y;
      if (!moving && Math.abs(dx) + Math.abs(dy) < 12) return;
      if (!moving) { moving = true; slot.className = 'slot dragged'; key.className += ' dragging'; }
      slot.style.webkitTransform = slot.style.transform = 'translate(' + dx + 'px,' + dy + 'px)';
      mark(slotAt(p.x, p.y));
    }
    function stop() {
      from = null;
      document.removeEventListener('mousemove', move, false);
      document.removeEventListener('mouseup', end, false);
    }
    function end(e) {
      if (!from) return;
      e.preventDefault();
      var to = target, moved = moving;
      stop();
      if (!moved) return edit(index);
      if (to < 0) return draw();
      var pages = copy(), list = pages[at].buttons;
      list.splice(to, 0, list.splice(index, 1)[0]);
      save(pages, at);
    }
    function start(e) {
      if (from || saving) return;
      e.preventDefault();
      from = point(e); moving = false; target = -1;
      if (e.type === 'mousedown') {
        document.addEventListener('mousemove', move, false);
        document.addEventListener('mouseup', end, false);
      }
    }
    key.addEventListener('touchstart', start, false);
    key.addEventListener('touchmove', move, false);
    key.addEventListener('touchend', end, false);
    key.addEventListener('touchcancel', function () { stop(); draw(); }, false);
    key.addEventListener('mousedown', start, false);
    key.addEventListener('click', function (e) { if (e.detail === 0) edit(index); }, false); // klavye
    key.addEventListener('keydown', function (e) { if (key.tagName === 'DIV' && (e.keyCode === 13 || e.keyCode === 32)) { e.preventDefault(); edit(index); } }, false);
  }

  function copy() {
    return data.pages.map(function (p) { return { name: p.name, auto: p.auto, columns: p.columns, buttons: p.buttons.slice() }; });
  }

  function save(pages, next, done) {
    if (saving) return;
    saving = true;
    P.call('POST', '/api/save', { version: data.version, pages: pages }, function (status, d) {
      saving = false;
      if (!data) return;
      if (status === 200) {
        data.version = d.version; data.pages = d.pages; at = next;
        draw();
        if (done) done();
        return;
      }
      if (status === 401) return P.showPair();
      if (status === 409) { sheet.hidden = true; open(); return; }
      draw();
      P.note(d.error || 'Bilgisayara ulaşılamıyor, kaydedilmedi.');
    });
  }

  function mix(b, more) { var o = {}, k; for (k in b) o[k] = b[k]; for (k in more) o[k] = more[k]; return o; }

  // ---------- Ayar ekranlarının ortak parçaları ----------
  var MAX = [6, 4];
  function begin(title, okText) {
    sheet.innerHTML = '';
    box = el('div', 'in');
    var head = el('div', 'top'), cancel = el('button', '', okText ? 'Vazgeç' : 'Kapat');
    if (okText) { var ok = el('button', 'main', okText); ok.type = 'submit'; head.appendChild(ok); }
    cancel.addEventListener('click', function () { sheet.hidden = true; }, false);
    head.appendChild(cancel);
    head.appendChild(el('h2', '', title));
    box.appendChild(head);
    sheet.onsubmit = function (e) { e.preventDefault(); };
    return box;
  }
  function reveal() { sheet.appendChild(box); sheet.hidden = false; sheet.scrollTop = 0; }
  function field(caption, id) {
    var f = el('div', 'field'), c = el(id ? 'label' : 'span', 'cap', caption);
    if (id) c.setAttribute('for', id);
    f.appendChild(c); box.appendChild(f);
    return f;
  }
  function input(id, value, placeholder) {
    var i = el('input'); i.type = 'text'; i.id = id; i.value = value; i.placeholder = placeholder || '';
    i.setAttribute('autocorrect', 'off'); i.setAttribute('autocapitalize', 'off'); i.spellcheck = false;
    return i;
  }
  function select(options, value, change, label) {
    var s = el('select');
    s.setAttribute('aria-label', label);
    for (var i = 0; i < options.length; i++) { var o = el('option', '', options[i][1]); o.value = options[i][0]; s.appendChild(o); }
    s.value = value;
    s.addEventListener('change', function () { change(s.value); }, false);
    return s;
  }
  function chips(parent, options, value, pick) {
    var all = options.map(function (o) {
      var c = el('button', 'chip', o[1]);
      c.addEventListener('click', function () { mark(o[0]); pick(o[0]); }, false);
      parent.appendChild(c);
      return c;
    });
    function mark(v) { all.forEach(function (c, i) { var on = options[i][0] === v; c.className = 'chip' + (on ? ' on' : ''); c.setAttribute('aria-pressed', String(on)); }); }
    mark(value);
  }
  function sizeField(d, min) {
    var f = field('Boyut');
    [['w', 'En', 0], ['h', 'Boy', 1]].forEach(function (k) {
      var g = el('span', 'step'), less = el('button', '', '−'), show = el('span', 'num'), more = el('button', '', '+');
      less.setAttribute('aria-label', k[1] + ' azalt'); more.setAttribute('aria-label', k[1] + ' artır');
      function set(v) { d[k[0]] = Math.max(min[k[2]], Math.min(MAX[k[2]], v)); show.textContent = k[1] + ' ' + d[k[0]]; }
      less.addEventListener('click', function () { set(d[k[0]] - 1); }, false);
      more.addEventListener('click', function () { set(d[k[0]] + 1); }, false);
      set(d[k[0]]);
      [less, show, more].forEach(function (e) { g.appendChild(e); });
      f.appendChild(g);
    });
  }
  // Sayfalarda geçen, hazır sayfası olan ve o an açık olan programlar.
  function programs(own) {
    var names = data.programs.slice(), seen = {};
    data.ready.forEach(function (t) { if (t.auto) names.unshift(t.auto); });
    data.pages.forEach(function (x) { if (x.auto) names.unshift(x.auto); });
    if (own) names.unshift(own);
    return names.filter(function (n) { var k = program(n).toLowerCase(); if (n !== own && seen.hasOwnProperty(k)) return false; seen[k] = true; return true; }).map(function (n) { return [n, program(n)]; });
  }
  function pageField(pick) {
    if (data.pages.length > 1) field('Sayfa').appendChild(select(data.pages.map(function (p, i) { return [String(i), p.name]; }), String(at), function (v) { pick(Number(v)); }, 'Sayfa'));
  }
  function deleteButton(index, text) {
    var del = el('button', 'del', text), sure = false;
    del.addEventListener('click', function () {
      if (!sure) { sure = true; del.className = 'del sure'; del.innerHTML = 'Silmek için tekrar dokun'; return; }
      var pages = copy();
      pages[at].buttons.splice(index, 1);
      save(pages, at, function () { sheet.hidden = true; });
    }, false);
    box.appendChild(del);
  }
  function store(index, out, home) {
    var pages = copy();
    if (index != null && home === at) pages[at].buttons[index] = out;
    else { if (index != null) pages[at].buttons.splice(index, 1); pages[home].buttons.push(out); }
    if (document.activeElement) document.activeElement.blur();
    save(pages, home, function () { sheet.hidden = true; });
  }

  // ---------- Ekleme: tuş veya widget ----------
  function addSheet() {
    begin('Ne eklensin?');
    var s = field('Uygulama'), all = el('button', 'pick wide', '');
    var f = field('Tuş'), key = el('button', 'pick', '');
    function card(e, icon, name, text) { e.innerHTML = svg(icon); var t = el('span'); t.appendChild(el('b', '', name)); t.appendChild(el('small', '', text)); e.appendChild(t); }
    card(all, 'export', 'Uygulama kur', 'OBS, Discord, Micup ve diğerleri: sayfa, tuşlar, ayarlar, kılavuz');
    all.className = 'pick wide';
    all.addEventListener('click', function () { window.DeckEdit.setup(); }, false);
    s.appendChild(all);
    card(key, 'cursor', 'Yeni tuş', 'Uygulama, kısayol, medya, OBS, sayfa ve diğerleri');
    key.className = 'pick wide';
    key.addEventListener('click', function () { edit(null); }, false);
    f.appendChild(key);
    var g = field('Widget');
    Object.keys(window.DeckWidgets.kinds).forEach(function (id) {
      var k = window.DeckWidgets.kinds[id], c = el('button', 'pick');
      card(c, k.icon, k.name, k.text);
      c.addEventListener('click', function () { widgetSheet(null, id); }, false);
      g.appendChild(c);
    });
    reveal();
  }

  function widgetSheet(index, id) {
    var b = index == null ? null : page().buttons[index], k = window.DeckWidgets.kinds[id], home = at;
    var d = { w: b ? b.w : Math.min(k.size[0], Math.max(page().columns, k.min[0])), h: b ? b.h : k.size[1], option: b ? b.option : { sayac: '25', olcum: 'cpu' }[id] || '' };
    begin(k.name, b ? 'Kaydet' : 'Ekle');
    if (id === 'saat') chips(field('Görünüm'), [['', 'Saat ve dakika'], ['saniye', 'Saniyeli'], ['ibre', 'İbreli']], d.option, function (v) { d.option = v; });
    if (id === 'ses') chips(field('Neyin sesi?'), [['', 'Genel ses'], ['hepsi', 'Bütün programlar']], d.option, function (v) { d.option = v; if (v && d.h < 2) d.h = 2; });
    if (id === 'olcum') field('Hangi bilgi?').appendChild(select(data.metrics, d.option, function (v) { d.option = v; }, 'Bilgi'));
    if (id === 'sayac') chips(field('Kaç dakika?'), [5, 10, 15, 25, 45, 60, 90].map(function (m) { return [String(m), String(m)]; }), d.option, function (v) { d.option = v; });
    if (id === 'hava') cityField(d);
    if (id === 'liste') field('Liste').appendChild(el('p', 'hint', 'Yapılacakları panelde artıya dokunarak eklersin. Bütün cihazlar aynı listeyi görür.'));
    sizeField(d, k.min);
    pageField(function (v) { home = v; });
    if (b) deleteButton(index, 'Widget\'ı sil');
    sheet.onsubmit = function (e) {
      e.preventDefault();
      if (id === 'hava' && !d.option) return P.note('Önce şehrini seç.');
      store(index, { id: b ? b.id : null, label: k.name, icon: '', repeat: false, kind: 'widget', value: id, option: d.option, color: '', w: d.w, h: d.h }, home);
    };
    reveal();
  }

  function cityField(d) {
    var f = field('Şehir', 'fCity'), q = input('fCity', '', 'Şehir adı yaz'), go = el('button', 'chip find', 'Ara'), list = el('div', 'found'), now = el('p', 'hint');
    function shown() { now.textContent = d.option ? 'Seçili: ' + d.option.split('|')[0] : 'Hava bilgisi Open-Meteo sitesinden gelir. Siteye yalnızca seçtiğin şehrin konumu gider.'; }
    function find() {
      list.innerHTML = '';
      list.appendChild(el('p', 'hint', 'Aranıyor…'));
      P.call('POST', '/api/city', { name: q.value }, function (status, r) {
        list.innerHTML = '';
        if (status === 401) return P.showPair();
        if (status !== 200) return list.appendChild(el('p', 'hint', r.error || 'Bilgisayara ulaşılamıyor.'));
        if (!r.cities.length) return list.appendChild(el('p', 'hint', 'Bu adla şehir bulunamadı.'));
        chips(list, r.cities.map(function (c) { return [c.option, c.name + (c.detail ? ', ' + c.detail : '')]; }), d.option, function (v) { d.option = v; shown(); });
      });
    }
    go.addEventListener('click', find, false);
    q.addEventListener('keydown', function (e) { if (e.keyCode === 13) { e.preventDefault(); find(); } }, false);
    [q, go, list, now].forEach(function (e) { f.appendChild(e); });
    shown();
  }

  // ---------- Görünüm: dokunulan seçenek hemen uygulanır ----------
  function lookSheet() {
    var l = data.look, all = data.looks, busy = false;
    function set(change) {
      if (busy) return;
      busy = true;
      P.call('POST', '/api/look', mix({ theme: l.theme, accent: l.accent, keys: l.keys, corners: l.corners }, change), function (status, r) {
        busy = false;
        if (!data) return;
        if (status === 401) return P.showPair();
        if (status !== 200) return P.note(r.error || 'Bilgisayara ulaşılamıyor, kaydedilmedi.');
        data.look = l = r.look; data.version = r.version;
        P.setLook(l); draw(); paint();
      });
    }
    function paint() {
      var top = sheet.hidden ? 0 : sheet.scrollTop;
      begin('Görünüm');
      var show = el('div', 'demo');
      [['Müzik', 'start'], ['Ses', 'volume-up'], ['Kaydet', 'save'], ['Kilitle', 'lock']].forEach(function (k) { var c = el('div', 'key'), s = el('div', 'cell'); P.face(c, { label: k[0], icon: k[1] }); s.appendChild(c); show.appendChild(s); });
      box.appendChild(show);
      var t = field('Tema');
      all.themes.forEach(function (x) {
        var c = el('button', 'theme' + (x[0] === l.theme ? ' on' : '')), art = el('span', 'art'), card = el('i'), dot = el('i');
        art.style.backgroundColor = x[2]; card.style.backgroundColor = x[3]; dot.style.backgroundColor = x[4];
        art.appendChild(card); art.appendChild(dot); c.appendChild(art); c.appendChild(el('span', '', x[1]));
        c.setAttribute('data-preview', x[0]);
        c.setAttribute('aria-pressed', String(x[0] === l.theme));
        c.addEventListener('click', function () { set({ theme: x[0], accent: x[5] }); }, false);
        t.appendChild(c);
      });
      var a = field('Vurgu rengi');
      all.accents.forEach(function (x) { a.appendChild(swatch(x[2], x[1], x[0] === l.accent, function () { set({ accent: x[0] }); })); });
      chips(field('Tuş renkleri'), all.keys, l.keys, function (v) { set({ keys: v }); });
      chips(field('Köşeler'), all.corners, l.corners, function (v) { set({ corners: v }); });
      box.appendChild(el('p', 'hint', 'Görünüm bütün cihazlarda değişir.'));
      var I = window.DeckIdle, f = field('Bekleme ekranı'), now = el('button', 'chip', 'Şimdi göster');
      chips(f, I.choices, I.minutes(), I.choose);
      now.addEventListener('click', I.show, false);
      f.appendChild(now);
      box.appendChild(el('p', 'hint', 'Yalnızca bu cihazda geçerli. Dokunulmayınca saat, hava ve çalan şarkı görünür; ekran daha önce kararıyorsa cihazın Otomatik Kilit süresini uzat.'));
      reveal();
      sheet.scrollTop = top;
    }
    paint();
  }
  function swatch(color, name, on, pick) {
    var c = el('button', 'swatch' + (on ? ' on' : ''));
    c.setAttribute('aria-label', name); c.setAttribute('aria-pressed', String(on));
    if (color) c.style.backgroundColor = color; else c.appendChild(document.createTextNode(name));
    c.addEventListener('click', pick, false);
    return c;
  }

  // ---------- Tuşun ve adımın yapacağı iş ----------
  function readLayout(text) { return text ? text.split('|').map(function (s) { var p = s.split('>'); return { program: p[0], screen: Number(p[1]), at: p[2], app: p[3] || '' }; }) : []; }
  function writeLayout(list) { return list.map(function (s) { return [s.program, s.screen, s.at, s.app].join('>'); }).join('|'); }
  function readKind(b) {
    var d = { repeat: b ? !!b.repeat : false, kind: 'app', app: '', url: '', mods: '', key: '', media: '', obs: '', scene: '', source: '', pc: '', power: '', to: '', behind: false, mute: '', share: 'Micup.exe', out1: '', out2: '', page: '', wait: '2', layout: [], steps: [], set: b && b.to || '' };
    var m = null;
    if (b) {
      if (b.kind === 'app') d.app = b.value;
      else if (b.kind === 'pc') { d.kind = 'pc'; d.pc = b.value; }
      else if (b.kind === 'output') { d.kind = 'output'; d.out1 = b.value.split('|')[0]; d.out2 = b.value.split('|')[1] || ''; }
      else if (b.kind === 'steps') { d.kind = 'steps'; d.steps = b.steps.map(function (s) { var x = readKind(s); x.was = s; return x; }); }
      else if (b.kind === 'layout') { d.kind = 'layout'; d.layout = readLayout(b.value); }
      else if (b.kind === 'wait') { d.kind = 'wait'; d.wait = b.value; }
      else if (b.kind === 'jog' || b.kind === 'mic') d.kind = b.kind;
      else if (b.kind === 'mute') { d.kind = 'mute'; d.mute = b.value; }
      else if (b.kind === 'share') { d.kind = 'share'; d.share = b.value; }
      else if (b.kind === 'page') { d.kind = 'page'; d.page = b.value; }
      else if (b.kind === 'power') { d.kind = 'power'; d.power = b.value; }
      else if (b.kind === 'obs') { d.kind = 'obs'; d.obs = b.value; d.scene = b.scene; d.source = b.source; }
      else if (b.kind === 'open' && /^https?:/i.test(b.value)) { d.kind = 'web'; d.url = b.value; }
      else if (b.kind === 'keys' && (m = /^([\^+!#]*)(?:\{(\w+)\}|([a-z0-9]))$/.exec(b.value)) && (data.media.indexOf(m[2]) >= 0 || data.keys.indexOf(m[2] || m[3]) >= 0)) {
        if (data.media.indexOf(m[2]) >= 0 && !m[1]) { d.kind = 'media'; d.media = m[2]; }
        else { d.kind = 'keys'; d.mods = m[1]; d.key = m[2] || m[3]; d.behind = /^arka:/.test(b.option); d.to = b.option.replace(/^arka:/, ''); }
      } else d.kind = 'custom';
    }
    return d;
  }
  function writeKind(d, b, out) {
    if (d.kind === 'app') { out.value = d.app; out.repeat = false; }
    else if (d.kind === 'web') { out.kind = 'open'; out.value = d.url && !/^[a-z]+:/i.test(d.url) ? 'https://' + d.url : d.url; }
    else if (d.kind === 'keys') { out.value = d.key ? d.mods + (d.key.length === 1 ? d.key : '{' + d.key + '}') : ''; out.option = d.to ? (d.behind ? 'arka:' : '') + d.to : ''; }
    else if (d.kind === 'mic') { out.value = 'hepsi'; out.repeat = false; }
    else if (d.kind === 'mute') { out.value = d.mute; out.repeat = false; }
    else if (d.kind === 'share') { out.value = d.share; out.repeat = false; }
    else if (d.kind === 'media') { out.kind = 'keys'; out.value = d.media ? '{' + d.media + '}' : ''; }
    else if (d.kind === 'pc') { out.value = d.pc; out.icon = ''; out.repeat = false; }
    else if (d.kind === 'output') { out.value = d.out1 + (d.out2 ? '|' + d.out2 : ''); out.repeat = false; }
    else if (d.kind === 'page') { out.value = d.page; out.repeat = false; }
    else if (d.kind === 'jog') { out.value = 'premiere'; out.repeat = false; }
    else if (d.kind === 'power') { out.value = d.power; out.repeat = false; }
    else if (d.kind === 'obs') { out.value = d.obs; if (d.obs === 'scene' || d.obs === 'source') out.scene = d.scene; if (d.obs === 'source') out.source = d.source; }
    else if (d.kind === 'layout') { out.value = writeLayout(d.layout); out.repeat = false; }
    else if (d.kind === 'wait') out.value = d.wait;
    else if (d.kind === 'steps') { out.repeat = false; out.steps = d.steps.map(function (x) { var o = { kind: x.kind, value: '', scene: '', source: '', option: '', to: canSet(x) ? x.set : '' }; writeKind(x, x.was, o); return { kind: o.kind, value: o.value, scene: o.scene, source: o.source, option: o.option, to: o.to }; }); }
    else { out.kind = b.kind; out.value = b.value; out.option = b.option; }
  }
  // Açılıp kapanan işler sırada kesin sonuç verebilir: hep aç, hep kapat.
  function canSet(d) { return d.kind === 'mic' || d.kind === 'mute' || d.kind === 'obs' && ['record', 'mic', 'stream', 'replay', 'source'].indexOf(d.obs) >= 0; }
  function setNames(d) {
    if (d.kind === 'obs' && d.obs === 'source') return ['Göster', 'Gizle', 'Değiştir'];
    if (d.kind === 'obs' && d.obs === 'replay') return ['Tutmaya başla', 'Tutmayı durdur', 'Kaydet'];
    return d.kind === 'obs' && d.obs !== 'mic' ? ['Başlat', 'Durdur', 'Değiştir'] : ['Aç', 'Kapat', 'Değiştir'];
  }
  function stepText(d) {
    var end = canSet(d) && d.set ? ': ' + setNames(d)[d.set === 'ac' ? 0 : 1].toLowerCase() : '', k = d.kind;
    if (k === 'app') return d.app ? d.app + ' aç' : '';
    if (k === 'web') return d.url.replace(/^https?:\/\/(www\.)?/i, '');
    if (k === 'keys') return d.key ? MODS.filter(function (m) { return d.mods.indexOf(m[0]) >= 0; }).map(function (m) { return m[1] + '+'; }).join('') + (KEYNAMES[d.key] || d.key.toUpperCase()) + (d.to ? ' (' + program(d.to) + ')' : '') : '';
    if (k === 'media') return d.media ? MEDIA[d.media][0] : '';
    if (k === 'obs') return d.obs === 'scene' ? (d.scene ? 'OBS sahnesi: ' + d.scene : '') : d.obs === 'source' ? (d.source ? 'OBS kaynağı ' + d.source + end : '') : d.obs === 'replay' ? 'OBS ' + (d.set ? 'son anlar' + end : 'son anları kaydet') : d.obs ? 'OBS ' + OBS[d.obs][0].toLowerCase() + end : '';
    if (k === 'mic') return 'Bilgisayar mikrofonu' + end;
    if (k === 'mute') return d.mute ? program(d.mute) + ' sesi' + end : '';
    if (k === 'share') return program(d.share) + ' ekran paylaş';
    if (k === 'output') return d.out1 === 'hepsi' ? 'Sonraki ses çıkışı' : d.out1 ? 'Ses: ' + d.out1 + (d.out2 ? ' / ' + d.out2 : '') : '';
    if (k === 'layout') return d.layout.length ? 'Ekran düzeni: ' + d.layout.map(function (s) { return s.app || program(s.program); }).join(', ') : '';
    if (k === 'page') return d.page;
    if (k === 'steps') return 'Sıralı işler';
    if (k === 'jog') return 'Kurgu tekerleği';
    if (k === 'power') return (data.power.filter(function (a) { return a[0] === d.power; })[0] || ['', ''])[1];
    if (k === 'wait') return d.wait.replace('.', ',') + ' saniye bekle';
    return 'Dosyada tanımlı iş';
  }

  // Seçilen işin ayarları. Sıralı işlerin adımları da aynı ayarları kullanır.
  function kindBody(d, b, body, suggest, inStep) {
    var BODY = {
      custom: function () { body.appendChild(el('p', 'hint', 'Bu işlem config.json dosyasında tanımlı ve orada değiştirilir: ' + b.value)); },
      app: function () {
        var q = input('fApp', '', 'Uygulama ara'), list = el('div', 'list');
        q.setAttribute('aria-label', 'Uygulama ara');
        function fill() {
          var want = q.value.toLowerCase(), names = data.apps.slice(), n = 0;
          list.innerHTML = '';
          if (d.app) { var at = names.indexOf(d.app); if (at >= 0) names.splice(at, 1); names.unshift(d.app); }
          names.forEach(function (a) {
            if (want && a.toLowerCase().indexOf(want) < 0) return;
            n++;
            var r = el('button', d.app === a ? 'on' : '', a);
            r.addEventListener('click', function () {
              for (var i = 0; i < list.children.length; i++) list.children[i].className = '';
              r.className = 'on'; d.app = a; suggest(a, '');
            }, false);
            list.appendChild(r);
          });
          if (!n) list.appendChild(el('p', 'hint', '  Bu adla uygulama yok.'));
        }
        q.addEventListener('input', fill, false);
        body.appendChild(q); body.appendChild(list);
        fill();
      },
      web: function () {
        var u = input('fUrl', d.url, 'https://youtube.com');
        u.setAttribute('aria-label', 'Web adresi');
        u.setAttribute('inputmode', 'url');
        u.addEventListener('input', function () { d.url = u.value; }, false);
        u.addEventListener('change', function () {
          var h = /^(?:https?:\/\/)?(?:www\.)?([^\/.]+)/i.exec(u.value);
          if (h) suggest(h[1].charAt(0).toUpperCase() + h[1].slice(1), d.icon || 'globe');
        }, false);
        body.appendChild(u);
      },
      keys: function () {
        MODS.forEach(function (mod) {
          var c = el('button', 'chip' + (d.mods.indexOf(mod[0]) >= 0 ? ' on' : ''), mod[1]);
          c.addEventListener('click', function () {
            d.mods = d.mods.indexOf(mod[0]) >= 0 ? d.mods.replace(mod[0], '') : d.mods + mod[0];
            c.className = 'chip' + (d.mods.indexOf(mod[0]) >= 0 ? ' on' : '');
          }, false);
          body.appendChild(c);
        });
        body.appendChild(select([['', 'Tuş seç']].concat(data.keys.map(function (k) { return [k, KEYNAMES[k] || k.toUpperCase()]; })), d.key, function (v) { d.key = v; }, 'Tuş'));
        if (!inStep && !d.held) repeatBox();
        var owner = el('div', 'second'), more = el('div');
        function drawMore() {
          more.innerHTML = '';
          if (!d.to) return;
          chips(more, [['', 'Yalnızca öndeyken bas'], ['arka', 'Arkadayken de bas']], d.behind ? 'arka' : '', function (v) { d.behind = !!v; });
          more.appendChild(el('p', 'hint', 'Arkadayken basmak yalnızca programın kendi ayarında "genel" veya "global" olan kısayollarda işe yarar.'));
        }
        owner.appendChild(select([['', 'Öndeki programa gönder']].concat(programs(d.to).map(function (p) { return [p[0], 'Yalnızca ' + p[1]]; })), d.to, function (v) { d.to = v; if (!v) d.behind = false; drawMore(); }, 'Hangi program'));
        owner.appendChild(more);
        body.appendChild(owner);
        drawMore();
      },
      mic: function () {
        if (!(b && b.kind === 'mic')) suggest('Bilgisayar mikrofonu', 'mic');
        body.appendChild(el('p', 'hint', 'Bilgisayara bağlı bütün mikrofonları kapatır ve açar. Hangi program açık olursa olsun çalışır, tuş o anki durumu gösterir.'));
      },
      mute: function () {
        body.appendChild(select([['', 'Program seç']].concat(programs(d.mute)), d.mute, function (v) { d.mute = v; if (v) suggest(program(v) + ' sesi', 'volume-up'); }, 'Program'));
        body.appendChild(el('p', 'hint', 'Yalnızca bu programın sesini kapatır ve açar. Listede yoksa programı önce bilgisayarda aç.'));
      },
      share: function () {
        if (!(b && b.kind === 'share')) suggest('Ekran paylaş', 'share');
        body.appendChild(select(programs(d.share), d.share, function (v) { d.share = v; }, 'Program'));
        body.appendChild(el('p', 'hint', 'Programı öne getirip ekran paylaşma düğmesine basar; ekranı bilgisayarda seçersin. Yeniden basınca paylaşımı bitirir. Micup için yapıldı, başka programlarda çalışmayabilir.'));
      },
      media: function () {
        body.appendChild(select([['', 'İşlem seç']].concat(data.media.map(function (k) { return [k, MEDIA[k][0]]; })), d.media, function (v) {
          d.media = v;
          if (v) { suggest(MEDIA[v][0], MEDIA[v][1]); d.repeat = v === 'Volume_Up' || v === 'Volume_Down'; }
        }, 'Medya işlemi'));
      },
      pc: function () {
        body.appendChild(select([['', 'Bilgi seç']].concat(data.metrics), d.pc, function (v) {
          d.pc = v;
          data.metrics.forEach(function (m) { if (m[0] === v) suggest(m[1], ''); });
        }, 'Bilgisayar bilgisi'));
        body.appendChild(el('p', 'hint', 'Değer tuşun üstünde canlı görünür. Tuşa basınca bilgisayar ekranı açılır.'));
      },
      output: function () {
        var second = el('div', 'second');
        function names(first, skip, own) {
          var l = first.slice(), all = data.outputs.slice();
          if (own && own !== 'hepsi' && !all.some(function (o) { return o.name === own; })) all.push({ name: own, active: false });
          all.forEach(function (o) { if (o.name !== skip) l.push([o.name, o.name + (o.active ? '' : ' (şu an bağlı değil)')]); });
          return l;
        }
        function name() {
          if (d.out1 === 'hepsi' || d.out2) return suggest('Ses çıkışı', 'speaker');
          data.outputs.forEach(function (o) { if (o.name === d.out1) suggest(o.name.split(' (')[0], o.phones ? 'headphones' : 'speaker'); });
        }
        function drawSecond() {
          second.innerHTML = '';
          if (d.out1 && d.out1 !== 'hepsi') second.appendChild(select(names([['', 'İkinci çıkış yok, hep buna geç']], d.out1, d.out2), d.out2, function (v) { d.out2 = v; name(); }, 'İkinci çıkış'));
        }
        body.appendChild(select(names([['', 'Çıkış seç'], ['hepsi', 'Bağlı olanlar arasında sırayla']], '', d.out1), d.out1, function (v) {
          d.out1 = v;
          if (v === 'hepsi' || !v || v === d.out2) d.out2 = '';
          name(); drawSecond();
        }, 'Ses çıkışı'));
        body.appendChild(second);
        drawSecond();
        body.appendChild(el('p', 'hint', 'İki çıkış seçersen tuş her basışta diğerine geçer ve o an açık olanı gösterir.'));
      },
      jog: function () {
        if (!(b && b.kind === 'jog')) suggest('Kurgu tekerleği', 'jog');
        body.appendChild(el('p', 'hint', 'Tuş, Premiere için parmakla çevrilen tekerleği açar.'));
      },
      layout: function () {
        if (!(b && b.kind === 'layout')) suggest('Ekran düzeni', 'layout');
        layoutBody(d, body);
      },
      wait: function () {
        var list = WAITS.slice();
        if (list.indexOf(d.wait) < 0) list.push(d.wait);
        body.appendChild(select(list.map(function (w) { return [w, w.replace('.', ',') + ' saniye']; }), d.wait, function (v) { d.wait = v; }, 'Süre'));
      },
      steps: function () {
        if (!(b && b.kind === 'steps')) suggest('Sıralı işler', 'list');
        stepList(d.steps, body);
      },
      page: function () {
        var names = data.pages.map(function (p) { return [p.name, p.name]; });
        if (d.page && !names.some(function (n) { return n[0] === d.page; })) names.push([d.page, d.page + ' (silinmiş)']);
        body.appendChild(select([['', 'Sayfa seç']].concat(names), d.page, function (v) { d.page = v; if (v) suggest(v, d.icon || (v === 'Ana sayfa' ? 'home' : 'folder')); }, 'Sayfa'));
      },
      power: function () {
        body.appendChild(select([['', 'İşlem seç']].concat(data.power), d.power, function (v) {
          d.power = v;
          data.power.forEach(function (a) { if (a[0] === v) suggest(a[1], a[2]); });
        }, 'Güç işlemi'));
        body.appendChild(el('p', 'hint', 'Tuşa basınca önce onay sorulur.'));
      },
      obs: function () {
        var extra = el('div');
        function drawSource() {
          var scenes = (data.scenes || []).slice(), names = [], all = data.sources || {};
          if (d.scene && scenes.indexOf(d.scene) < 0) scenes.push(d.scene);
          (d.scene ? [d.scene] : scenes).forEach(function (s) { (all[s] || []).forEach(function (n) { if (names.indexOf(n) < 0) names.push(n); }); });
          if (d.source && names.indexOf(d.source) < 0) names.push(d.source);
          extra.style.marginTop = '8px';
          if (data.scenes || d.source) {
            var second = el('div', 'second');
            extra.appendChild(select([['', 'O an açık olan sahnede']].concat(scenes.map(function (s) { return [s, 'Sahne: ' + s]; })), d.scene, function (v) { d.scene = v; if (v && (all[v] || []).indexOf(d.source) < 0) d.source = ''; drawScene(); }, 'Hangi sahnede'));
            second.appendChild(select([['', 'Kaynak seç']].concat(names.map(function (n) { return [n, n]; })), d.source, function (v) { d.source = v; if (v) suggest(v, 'eye'); }, 'Kaynak'));
            extra.appendChild(second);
            extra.appendChild(el('p', 'hint', 'Kaynak görünürken tuş yanar. Grup içindeki kaynaklar listede yoktur, grubun kendisi seçilebilir.'));
          }
          if (!data.scenes) extra.appendChild(el('p', 'hint', 'Kaynakları görmek için bilgisayarda OBS\'i aç, sonra Düzenle\'ye yeniden gir.'));
        }
        function drawScene() {
          extra.innerHTML = '';
          if (d.obs === 'stream') extra.appendChild(el('p', 'hint', inStep === true ? 'Sırada onay sorulmaz; tuşa basınca yayın doğrudan başlar veya biter.' : 'Tuşa basınca önce onay sorulur.'));
          if (d.obs === 'replay') extra.appendChild(el('p', 'hint', 'OBS son anları bellekte tutar, tuş onları dosyaya kaydeder. Tutma kapalıysa ilk basış başlatır. Önce OBS\'te Ayarlar > Çıkış bölümünden Tekrar Oynatma Arabelleği\'ni etkinleştir; süre de orada seçilir.'));
          if (d.obs === 'source') return drawSource();
          if (d.obs !== 'scene') return;
          var names = (data.scenes || []).slice();
          if (d.scene && names.indexOf(d.scene) < 0) names.push(d.scene);
          extra.style.marginTop = '8px';
          if (names.length) extra.appendChild(select([['', 'Sahne seç']].concat(names.map(function (s) { return [s, s]; })), d.scene, function (v) { d.scene = v; if (v) suggest(v, 'scene'); }, 'Sahne'));
          if (!data.scenes) extra.appendChild(el('p', 'hint', 'Sahneleri görmek için bilgisayarda OBS\'i aç, sonra Düzenle\'ye yeniden gir.'));
        }
        body.appendChild(select([['', 'İşlem seç']].concat(Object.keys(OBS).map(function (k) { return [k, OBS[k][0]]; })), d.obs, function (v) {
          d.obs = v; drawScene();
          if (v && v !== 'scene' && v !== 'source') suggest(OBS[v][0], OBS[v][1]);
        }, 'OBS işlemi'));
        body.appendChild(extra);
        drawScene();
      }
    };

    function repeatBox() {
      var c = el('button', 'chip' + (d.repeat ? ' on' : ''), 'Basılı tutunca tekrarla');
      c.style.marginTop = '8px';
      c.addEventListener('click', function () { d.repeat = !d.repeat; c.className = 'chip' + (d.repeat ? ' on' : ''); }, false);
      body.appendChild(c);
    }
    BODY[d.kind]();
  }

  // Hangi program hangi ekranın neresinde dursun?
  function layoutBody(d, body) {
    var info = null, take = el('button', 'more', 'Şu anki dizilişi al'), map = el('div', 'screens'), list = el('div', 'flow'), foot = el('div'), result = el('p', 'hint'), openAt = -1, running = false;
    result.setAttribute('role', 'status');
    function name(s) { return s.app || program(s.program); }
    function place(at) { var p = PLACES.filter(function (x) { return x[0] === at; })[0]; return p ? p[1] : 'Kendi yeri'; }
    function screenName(n) { return 'Ekran ' + n + (n === 1 ? ' (asıl)' : ''); }
    function count() { return d.layout.reduce(function (m, s) { return Math.max(m, s.screen); }, info ? info.screens.length : 1); }
    function load(then) {
      P.call('GET', '/api/dizilis', null, function (status, r) {
        if (!body.parentNode) return;
        if (status !== 200) { result.textContent = r.error || 'Açık pencereler okunamadı, yeniden dene.'; return; }
        info = r;
        if (then) then();
        draw();
      });
    }
    function draw() {
      map.innerHTML = list.innerHTML = foot.innerHTML = '';
      var many = count() > 1;
      for (var n = 1; d.layout.length && n <= count(); n++) (function (n) {
        var s = info && info.screens[n - 1], cell = el('div', 'screen'), view = el('div', 'view');
        view.style.paddingTop = s ? Math.min(180, s[1] / s[0] * 100) + '%' : '56%';
        cell.style.width = many ? '50%' : '100%';
        d.layout.forEach(function (x, i) {
          if (x.screen !== n) return;
          var a = x.at.split(','), w = el('button', 'win' + (openAt === i ? ' on' : ''), name(x));
          w.style.left = a[0] + '%'; w.style.top = a[1] + '%'; w.style.width = a[2] + '%'; w.style.height = a[3] + '%';
          w.setAttribute('aria-label', name(x) + ', ' + place(x.at));
          w.addEventListener('click', function () { openAt = openAt === i ? -1 : i; draw(); }, false);
          view.appendChild(w);
        });
        cell.appendChild(view);
        if (many) cell.appendChild(el('p', 'hint', screenName(n) + (info && !s ? ': bağlı değil' : '')));
        map.appendChild(cell);
      })(n);
      d.layout.forEach(function (x, i) { list.appendChild(row(x, i, many)); });
      if (info && d.layout.length < MAX_SPOTS) {
        var names = info.open.map(function (o, i) { return [String(i), o.app || program(o.program)]; });
        foot.appendChild(select([['', '+ Açık bir programı ekle']].concat(names), '', function (v) {
          if (v === '') return;
          var o = info.open[Number(v)];
          d.layout.push({ program: o.program, screen: 1, at: '0,0,50,100', app: o.app });
          openAt = d.layout.length - 1; draw();
        }, 'Program ekle'));
        foot.appendChild(el('p', 'hint', 'Listede olmayan programı önce bilgisayarda aç, sonra bu ekrana yeniden gir.'));
      }
      if (d.layout.length) {
        var test = el('button', 'more', running ? 'Diziliyor…' : 'Şimdi dene');
        test.disabled = running;
        test.addEventListener('click', tryIt, false);
        foot.appendChild(test);
      }
      take.disabled = running;
    }
    function row(x, i, many) {
      var r = el('div', 'job' + (openAt === i ? ' open' : '')), head = el('button', 'head'), p = el('div', 'panel');
      head.appendChild(el('span', 'no', String(i + 1)));
      head.appendChild(el('span', 'what', name(x) + ' · ' + (many ? 'ekran ' + x.screen + ', ' : '') + place(x.at).toLowerCase()));
      head.setAttribute('aria-expanded', String(openAt === i));
      head.addEventListener('click', function () { openAt = openAt === i ? -1 : i; draw(); }, false);
      r.appendChild(head);
      if (openAt !== i) return r;
      if (many) {
        var all = [];
        for (var n = 1; n <= count(); n++) all.push([String(n), screenName(n)]);
        p.appendChild(select(all, String(x.screen), function (v) { x.screen = Number(v); draw(); }, 'Ekran'));
      }
      var second = el('div', many ? 'second' : ''), places = PLACES.slice(), del = el('button', '', 'Düzenden çıkar'), tools = el('div', 'tools');
      if (place(x.at) === 'Kendi yeri') places.unshift([x.at, 'Kendi yeri']);
      second.appendChild(select(places, x.at, function (v) { x.at = v; draw(); }, 'Yer'));
      p.appendChild(second);
      if (info && !x.app) p.appendChild(el('p', 'hint', 'Bu program Başlat menüsünde bulunamadı; tuş onu yerine koyar ama kapalıysa açamaz.'));
      del.addEventListener('click', function () { d.layout.splice(i, 1); openAt = -1; draw(); }, false);
      tools.appendChild(del); p.appendChild(tools); r.appendChild(p);
      return r;
    }
    function tryIt() {
      running = true; result.textContent = ''; draw();
      function end(text) { running = false; result.textContent = text; draw(); }
      P.call('POST', '/api/dizilis', { layout: writeLayout(d.layout) }, function (status, r) {
        if (status !== 200) return end(r.error || 'Bilgisayara ulaşılamıyor.');
        (function look() {
          setTimeout(function () {
            if (!body.parentNode) return;
            P.call('POST', '/api/dizilis', { state: true }, function (status, now) {
              if (status !== 200) return end(now.error || 'Bilgisayara ulaşılamıyor.');
              if (now.run && now.run.run === r.run && !now.run.ended) return look();
              end(now.run && now.run.error ? now.run.error + '.' : 'Pencereler yerinde.');
            });
          }, 500);
        })();
      });
    }
    take.addEventListener('click', function () {
      load(function () {
        d.layout = readLayout(info.now); openAt = -1;
        result.textContent = d.layout.length ? '' : 'Açık bir pencere bulunamadı.';
      });
    }, false);
    body.appendChild(el('p', 'hint first', 'Bilgisayarda pencerelerini istediğin gibi diz, sonra dizilişi al. Tuşa basınca hepsi yerine gider, kapalı olanlar açılır.'));
    [take, map, list, foot, result].forEach(function (e) { body.appendChild(e); });
    draw();
    load();
  }

  // Adımlar: dokununca altında açılır, okla yer değiştirir.
  function stepList(steps, body) {
    var list = el('div', 'flow'), openAt = steps.length ? -1 : 0;
    if (!steps.length) steps.push(readKind(null));
    function draw() {
      list.innerHTML = '';
      steps.forEach(function (d, i) { list.appendChild(row(d, i)); });
      if (steps.length < MAX_STEPS) {
        var add = el('button', 'more', '+ Adım ekle');
        add.addEventListener('click', function () { steps.push(readKind(null)); openAt = steps.length - 1; draw(); }, false);
        list.appendChild(add);
      }
    }
    function row(d, i) {
      var r = el('div', 'job'), head = el('button', 'head'), text = el('span', 'what');
      head.appendChild(el('span', 'no', String(i + 1)));
      head.appendChild(text);
      function name() { var t = stepText(d); text.textContent = t || 'Ne yapacağını seç'; text.className = t ? 'what' : 'what empty'; }
      name();
      head.setAttribute('aria-expanded', String(openAt === i));
      head.addEventListener('click', function () { openAt = openAt === i ? -1 : i; draw(); }, false);
      r.appendChild(head);
      if (openAt === i) { r.className = 'job open'; r.appendChild(panel(d, i, name)); }
      return r;
    }
    function panel(d, i, name) {
      var p = el('div', 'panel'), kinds = el('div'), inner = el('div', 'body'), set = el('div', 'set'), tools = el('div', 'tools');
      function drawSet() {
        set.innerHTML = '';
        if (canSet(d)) { var n = setNames(d); chips(set, [['', n[2]], ['ac', n[0]], ['kapat', n[1]]], d.set, function (v) { d.set = v; }); }
      }
      function drawInner() { inner.innerHTML = ''; kindBody(d, d.was, inner, function () {}, true); drawSet(); }
      chips(kinds, d.was && readKind(d.was).kind === 'custom' ? STEPS.concat([['custom', 'Özel']]) : STEPS, d.kind, function (v) { d.kind = v; drawInner(); });
      // Seçim değiştikçe adımın adı da yenilenir.
      ['click', 'change', 'input'].forEach(function (t) { inner.addEventListener(t, function () { name(); if (t === 'change') drawSet(); }, false); });
      set.addEventListener('click', name, false); kinds.addEventListener('click', name, false);
      function tool(caption, on, run) { var c = el('button', '', caption); c.disabled = !on; c.addEventListener('click', run, false); tools.appendChild(c); }
      function swap(to) { var x = steps[i]; steps[i] = steps[to]; steps[to] = x; openAt = to; draw(); }
      tool('Yukarı', i > 0, function () { swap(i - 1); });
      tool('Aşağı', i < steps.length - 1, function () { swap(i + 1); });
      tool('Adımı sil', steps.length > 1, function () { steps.splice(i, 1); openAt = -1; draw(); });
      drawInner();
      [kinds, inner, set, tools].forEach(function (e) { p.appendChild(e); });
      return p;
    }
    body.appendChild(el('p', 'hint first', 'Tuşa basınca adımlar sırayla yapılır. Bir adım olmazsa sıra durur; tuşa yeniden basmak da durdurur. Yeni açılan OBS\'in hazır olması kendiliğinden beklenir.'));
    body.appendChild(list);
    draw();
  }

  // ---------- Tek tuşun ayarları ----------
  function edit(index) {
    var b = index == null ? null : page().buttons[index];
    if (b && b.kind === 'widget') return window.DeckWidgets.kinds[b.value] ? widgetSheet(index, b.value) : null;
    var d = readKind(b), keepLabel = !!b, keepIcon = !!b;
    d.label = b ? b.label : ''; d.icon = b ? b.icon : ''; d.color = b ? b.color : ''; d.w = b ? b.w : 1; d.h = b ? b.h : 1;

    begin(b ? 'Tuşu düzenle' : 'Yeni tuş', 'Kaydet');

    // Yeni tuşta ad ve simge, yapılan seçime göre kendiliğinden dolar.
    function suggest(label, icon) {
      if (!keepLabel) { d.label = label; name.value = label; }
      if (icon != null) { d.icon = icon; drawIcons(); } else preview();
    }
    // Kaydedilince tuşun nasıl duracağı. Yeni seçilen uygulamanın simgesi ancak kayıttan sonra gelir.
    var sampleKey = el('div', 'key');
    sampleKey.setAttribute('aria-hidden', 'true');
    function preview() {
      P.face(sampleKey, { color: d.color, label: d.label || 'Yeni tuş', icon: d.icon, pc: d.kind === 'pc' ? d.pc || 'cpu' : null, image: b && !d.icon && d.kind === 'app' && d.app === b.value ? b.image : null });
    }

    var name = input('fName', d.label, 'Tuşun adı');
    name.maxLength = 40;
    name.addEventListener('input', function () { d.label = name.value; keepLabel = !!name.value; preview(); }, false);
    var who = field('Ad', 'fName');
    who.className = 'field who';
    who.insertBefore(sampleKey, who.firstChild);
    who.appendChild(name);

    var kindField = field('Ne yapsın?'), kinds = el('div', 'kinds'), body = el('div', 'body');
    kindField.appendChild(kinds); kindField.appendChild(body);

    // Basılı tutunca yapılacak ikinci iş; aynı ayarları kullanır.
    var had = b && b.hold || null, h = null, holdField = field('Basılı tutunca'), holdBody = el('div');
    chips(holdField, [['', 'Bir şey yapma'], ['var', 'Başka bir iş yap']], had ? 'var' : '', function (v) { if (!!v !== !!d.held) setHold(!!v); });
    holdField.appendChild(holdBody);
    function setHold(on) {
      holdBody.innerHTML = '';
      d.held = on;
      if (!on) return;
      d.repeat = false;
      if (!h) { h = readKind(had); h.label = had ? had.label : ''; h.typed = !!had; }
      var text = input('fHold', h.label, 'Adı (basılı tutunca görünür)'), list = el('div', 'kinds'), inner = el('div', 'body');
      text.maxLength = 40;
      text.setAttribute('aria-label', 'Basılı tutma işinin adı');
      text.addEventListener('input', function () { h.label = text.value; h.typed = !!text.value; }, false);
      function name(v) { if (!h.typed) { h.label = v.slice(0, 40); text.value = h.label; } }
      function fill() { inner.innerHTML = ''; kindBody(h, had, inner, name, 'hold'); }
      var kindList = KINDS.filter(function (k) { return k[0] !== 'pc'; });
      chips(list, had && readKind(had).kind === 'custom' ? kindList.concat([['custom', 'Özel']]) : kindList, h.kind, function (v) { h.kind = v; name(''); fill(); });
      fill();
      [list, inner, text].forEach(function (e) { holdBody.appendChild(e); });
      text.style.marginTop = '10px';
      holdBody.appendChild(el('p', 'hint', 'Kısa dokununca tuşun kendi işi, yarım saniye basılı tutunca bu iş yapılır.'));
    }
    var iconField = field('Simge'), icons = el('div', 'icons');
    iconField.appendChild(icons);

    function drawKind() {
      kinds.innerHTML = '';
      var list = d.kind === 'custom' || (b && b.wasCustom) ? KINDS.concat([['custom', 'Özel']]) : KINDS;
      if (d.kind === 'custom') b.wasCustom = true;
      list.forEach(function (k) {
        var c = el('button', 'chip' + (d.kind === k[0] ? ' on' : ''), k[1]);
        c.addEventListener('click', function () {
          d.kind = k[0];
          if (!keepLabel) d.label = name.value = ''; // önceki seçimin önerdiği ad ve simge kalmasın
          if (!keepIcon) d.icon = '';
          drawKind(); drawIcons();
        }, false);
        kinds.appendChild(c);
      });
      iconField.hidden = d.kind === 'pc'; // bu tuşta simgenin yerinde canlı değer durur
      body.innerHTML = '';
      kindBody(d, b, body, suggest, false);
    }

    function drawIcons() {
      preview();
      icons.innerHTML = '';
      function add(value, cls, html, label) {
        var c = el('button', cls + (d.icon === value ? ' on' : ''));
        c.innerHTML = html;
        c.setAttribute('aria-label', label);
        c.addEventListener('click', function () { d.icon = value; keepIcon = !!value; drawIcons(); }, false);
        icons.appendChild(c);
      }
      add('', 'ico auto', d.kind === 'app' ? 'Uygulamanınki' : 'Baş harf', 'Otomatik simge');
      Object.keys(P.icons).forEach(function (k) { add(k, 'ico', svg(k), k); });
      var own = input('fIcon', known(d.icon) ? '' : d.icon, 'veya bir emoji yaz');
      own.maxLength = 8;
      own.setAttribute('aria-label', 'Emoji veya harf');
      own.addEventListener('input', function () { d.icon = own.value; keepIcon = !!own.value; preview(); for (var i = 0; i < icons.children.length - 1; i++) icons.children[i].className = icons.children[i].className.replace(' on', ''); }, false);
      icons.appendChild(own);
    }

    var colors = field('Renk');
    function drawColors() {
      while (colors.children.length > 1) colors.removeChild(colors.lastChild);
      COLORS.forEach(function (c) {
        colors.appendChild(swatch(c[0] === 'gri' ? '#8b95a5' : c[0] ? 'hsl(' + P.colors[c[0]] + ',62%,58%)' : '', c[1], d.color === c[0], function () { d.color = c[0]; drawColors(); preview(); }));
      });
    }
    drawColors();
    sizeField(d, [1, 1]);
    var home = at;
    pageField(function (v) { home = v; });

    setHold(!!had);
    drawKind();
    drawIcons();

    if (b) deleteButton(index, 'Tuşu sil');

    sheet.onsubmit = function (e) {
      e.preventDefault();
      var out = { id: b ? b.id : null, label: d.label, icon: d.icon, repeat: d.repeat, kind: d.kind, value: '', option: '', color: d.color, w: d.w, h: d.h };
      writeKind(d, b, out);
      if (d.kind === 'layout' && !d.layout.length) return P.note('Önce şu anki dizilişi al ya da bir program ekle.');
      if (!/\S/.test(out.label)) {
        P.note(out.value ? 'Tuşa bir ad ver.' : 'Önce tuşun ne yapacağını seç.');
        sheet.scrollTop = 0;
        return out.value ? name.focus() : null;
      }
      if (d.held) {
        var o = { label: h.label || stepText(h).slice(0, 40), kind: h.kind, value: '', scene: '', source: '', option: '' };
        writeKind(h, had, o);
        if (!o.value && o.kind !== 'steps') return P.note('Basılı tutunca ne yapacağını seç.');
        delete o.repeat; delete o.icon;
        out.hold = o; out.repeat = false;
      }
      store(index, out, home);
    };
    reveal();
  }

  // ---------- Sayfa ayarları ----------
  function pageSheet(index) {
    var p = index == null ? null : data.pages[index], ready = null, typed = !!p, place = index, auto = p ? p.auto : '';
    begin(p ? 'Sayfa ayarı' : 'Yeni sayfa', 'Kaydet');

    var name = el('input'), nameField = el('div', 'field'), cap = el('label', 'cap', 'Ad');
    name.type = 'text'; name.id = 'fPage'; name.maxLength = 20; name.value = p ? p.name : ''; name.placeholder = 'Örneğin Oyun';
    name.addEventListener('input', function () { typed = !!name.value; }, false);
    cap.setAttribute('for', 'fPage');
    nameField.appendChild(cap); nameField.appendChild(name);

    var autoField = el('div', 'field'), autoSel = el('select');
    autoField.appendChild(el('span', 'cap', 'Bu program öne gelince aç'));
    autoSel.setAttribute('aria-label', 'Bu program öne gelince aç');
    autoField.appendChild(autoSel);
    autoField.appendChild(el('p', 'hint', 'Listede olmayan programı önce bilgisayarda aç, sonra Düzenle\'ye yeniden gir.'));
    function drawAuto() {
      autoSel.innerHTML = '';
      autoSel.appendChild(el('option', '', 'Hiçbiri'));
      autoSel.children[0].value = '';
      programs(auto).forEach(function (n) {
        var o = el('option', '', n[1]);
        o.value = n[0];
        autoSel.appendChild(o);
      });
      autoSel.value = auto;
    }
    autoSel.addEventListener('change', function () { auto = autoSel.value; }, false);
    drawAuto();

    if (!p) {
      var auto2 = el('button', 'back', 'Uygulama kurulumu ›');
      auto2.addEventListener('click', function () { window.DeckEdit.setup(); }, false);
      box.appendChild(auto2);
      var pick = el('div', 'field'), hint = el('p', 'hint');
      pick.appendChild(el('span', 'cap', 'Neyle başlasın?'));
      var chips = [null].concat(data.ready).map(function (t) {
        var c = el('button', 'chip', t ? t.name : 'Boş');
        c.addEventListener('click', function () { choose(t, c); }, false);
        pick.appendChild(c);
        return c;
      });
      var choose = function (t, c) {
        chips.forEach(function (x) { x.className = 'chip' + (x === c ? ' on' : ''); });
        ready = t;
        if (!typed) name.value = t ? t.name : '';
        if (t) { auto = t.auto; drawAuto(); }
        hint.innerHTML = '';
        hint.appendChild(document.createTextNode(t ? t.buttons.map(function (b) { return b.label; }).join(', ') : 'Tuşları sonra kendin eklersin.'));
      };
      pick.appendChild(hint);
      box.appendChild(pick);
      choose(null, chips[0]);
    }
    box.appendChild(nameField);
    box.appendChild(autoField);

    if (p && data.pages.length > 1) {
      var order = el('div', 'field'), sel = el('select');
      order.appendChild(el('span', 'cap', 'Sırası'));
      sel.setAttribute('aria-label', 'Sırası');
      data.pages.forEach(function (x, i) { var o = el('option', '', String(i + 1)); o.value = String(i); sel.appendChild(o); });
      sel.value = String(index);
      sel.addEventListener('change', function () { place = Number(sel.value); }, false);
      order.appendChild(sel);
      box.appendChild(order);

      var del = el('button', 'del', 'Sayfayı sil'), sure = false;
      del.addEventListener('click', function () {
        if (!sure) { sure = true; del.className = 'del sure'; del.innerHTML = ''; del.appendChild(document.createTextNode(p.buttons.length + ' tuşla birlikte silmek için tekrar dokun')); return; }
        var pages = copy();
        pages.splice(index, 1);
        save(pages, Math.min(index, pages.length - 1), function () { sheet.hidden = true; });
      }, false);
      box.appendChild(del);
    }
    sheet.onsubmit = function (e) {
      e.preventDefault();
      if (document.activeElement) document.activeElement.blur();
      var pages = copy();
      if (p) {
        var mine = pages.splice(index, 1)[0];
        // Bu sayfaya götüren tuşlar yeni adı izler.
        var before = mine.name, after = name.value.replace(/^\s+|\s+$/g, '');
        if (after !== before) pages.concat([mine]).forEach(function (x) { x.buttons = x.buttons.map(function (k) { if (k.hold && k.hold.kind === 'page' && k.hold.value === before) k = mix(k, { hold: mix(k.hold, { value: after }) }); return k.kind === 'page' && k.value === before ? mix(k, { value: after }) : k; }); });
        mine.name = name.value; mine.auto = auto;
        pages.splice(place, 0, mine);
      } else {
        place = pages.length;
        pages.push({ name: name.value, auto: auto, columns: ready ? ready.columns : 5, buttons: ready ? ready.buttons.map(function (b) {
          return { id: null, label: b.label, icon: b.icon, repeat: b.repeat, kind: b.kind, value: b.value, scene: b.scene, option: b.option, color: b.color, w: b.w, h: b.h };
        }) : [] });
      }
      save(pages, place, function () { sheet.hidden = true; });
    };
    reveal();
  }

  function columns(by) {
    var n = Math.max(1, Math.min(10, page().columns + by)), pages = copy();
    if (n === page().columns) return;
    pages[at].columns = n;
    save(pages, at);
  }

  $('editOpen').addEventListener('click', open, false);
  $('editDone').addEventListener('click', function () { P.remember(at, page().name); close(); P.pause(false); }, false);
  $('pageEdit').addEventListener('click', function () { pageSheet(at); }, false);
  $('editAdd').addEventListener('click', addSheet, false);
  $('lookOpen').addEventListener('click', lookSheet, false);
  $('colLess').addEventListener('click', function () { columns(-1); }, false);
  $('colMore').addEventListener('click', function () { columns(1); }, false);
  window.addEventListener('resize', function () { if (data) P.place(grid, page().columns); }, false);
  // Panelde şehri seçilmemiş hava kutusuna dokununca doğrudan onun ayarı açılır.
  function widgetById(id) {
    if (data) return;
    open(function () {
      at = Math.min(P.page(), data.pages.length - 1);
      draw();
      page().buttons.forEach(function (b, i) { if (b.id === id) edit(i); });
    });
  }
  window.DeckEdit = { widget: widgetById, el: el, begin: begin, field: function (t) { return field(t); }, reveal: reveal, reload: open, close: close, refit: function () { if (data) P.place(grid, page().columns); } };
})();
