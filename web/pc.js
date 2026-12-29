// Bilgisayar ekranı: her ölçü kendi kutusunda, son 5 dakikanın çizgisiyle. app.js gibi ES5 ile yazıldı.
(function () {
  'use strict';
  var P = window.DeckPanel;
  var box = document.getElementById('pc'), tilesEl = document.getElementById('pcTiles'), side = document.getElementById('pcSide');
  var open = false, timer = null, tiles = {}, data = null, by = 'cpu', images = {};
  var TILES = [['cpu-temp', 'İşlemci sıcaklığı'], ['cpu', 'İşlemci kullanımı'], ['gpu-temp', 'Ekran kartı sıcaklığı'],
    ['gpu', 'Ekran kartı kullanımı'], ['ram', 'Bellek'], ['vram', 'Ekran belleği']];

  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text != null) e.appendChild(document.createTextNode(text));
    if (tag === 'button') e.type = 'button';
    return e;
  }
  function put(e, text) { if (e.textContent !== text) e.textContent = text; }
  function gb(n) { var v = n / 1073741824; return (v < 100 ? v.toFixed(1).replace('.', ',') : String(Math.round(v))) + ' GB'; }
  function memory(n) { return n < 1073741824 ? Math.round(n / 1048576) + ' MB' : gb(n); }
  function speed(n) { return n == null ? '–' : n < 1048576 ? Math.round(n / 1024) + ' KB/sn' : (n / 1048576).toFixed(1).replace('.', ',') + ' MB/sn'; }
  function ago(s) { return s < 60 ? s + ' sn önce' : Math.floor(s / 60) + ' dk ' + (s % 60 ? s % 60 + ' sn ' : '') + 'önce'; }

  function tile(t) {
    var id = t[0], root = el('div', 'stat'), card = el('div', 'card'), big = el('div', 'big'), value = document.createTextNode(''), state = el('span'), sub = el('div', 'sub');
    var ink = P.metricColor(id);
    var plot = el('div'), at = el('div', 'at'), past = [], point = null, last = null, data = { keep: 150, step: 2 };
    card.appendChild(el('div', 'name', t[1]));
    big.appendChild(value); big.appendChild(state);
    card.appendChild(big); card.appendChild(sub); card.appendChild(plot); card.appendChild(at);
    root.appendChild(card);
    at.hidden = true;

    function y(v) { var low = /temp$/.test(id) ? 30 : 0; return 51 - 46 * Math.max(0, Math.min(1, (v - low) / (100 - low))); }
    function draw() {
      var keep = data.keep - 1, off = data.keep - past.length, line = '', area = '', from = null, x = 0;
      past.concat([null]).forEach(function (v, i) {
        if (v == null) { if (from !== null) area += 'L' + x + ',54L' + from + ',54z'; from = null; return; }
        x = i + off;
        var p = (from === null ? 'M' : 'L') + x + ',' + y(v).toFixed(1);
        if (from === null) from = x;
        line += p; area += p;
      });
      plot.innerHTML = '<svg viewBox="0 0 ' + keep + ' 54" preserveAspectRatio="none" aria-hidden="true"><path d="' + area + '" fill="' + ink + '" fill-opacity=".12" stroke="none"/><path d="' + line + '" stroke="' + ink + '" vector-effect="non-scaling-stroke"/></svg>';
    }
    function text() {
      var i = point === null ? -1 : Math.round(point * (data.keep - 1)) - (data.keep - past.length), old = i >= 0 && past[i] != null;
      at.hidden = !old;
      if (old) at.style.left = point * 100 + '%';
      value.nodeValue = P.reading(id, old ? past[i] : last.now);
      put(state, old ? '' : last.level === 'hot' ? 'Çok yüksek' : last.level === 'warm' ? 'Yüksek' : '');
      put(sub, old ? ago((past.length - 1 - i) * data.step) : last.sub);
      root.className = 'stat ' + (old ? '' : last.level);
    }
    // Parmağı kutuda gezdirince o anki değer okunur.
    function look(x) { var r = card.getBoundingClientRect(); point = Math.max(0, Math.min(1, (x - r.left) / r.width)); if (last) text(); }
    function leave() { point = null; if (last) text(); }
    card.addEventListener('touchstart', function (e) { look(e.touches[0].clientX); }, false);
    card.addEventListener('touchmove', function (e) { look(e.touches[0].clientX); }, false);
    card.addEventListener('touchend', function (e) { e.preventDefault(); leave(); }, false);
    card.addEventListener('touchcancel', leave, false);
    card.addEventListener('mousemove', function (e) { look(e.clientX); }, false);
    card.addEventListener('mouseleave', leave, false);
    return { root: root, update: function (s, info, all) {
      data = all;
      past = s.past;
      // Bu bilgisayarda okunamayan ölçü yer kaplamaz.
      root.hidden = past.length > 2 && !past.some(function (v) { return v != null; }) && !(id === 'vram' && info.vram);
      last = { now: s.now, level: s.level, sub: detail(id, info) };
      draw(); text();
    } };
  }

  function detail(id, info) {
    if (id === 'cpu' || id === 'cpu-temp') return info.cpuName || '';
    if (id === 'gpu') return (info.gpuName || '') + (info.watts != null ? (info.gpuName ? ', ' : '') + info.watts + ' W' : '');
    if (id === 'gpu-temp') return info.gpuName || '';
    var m = id === 'ram' ? info.ram : info.vram;
    return m ? gb(m[0]) + (m[1] ? ' / ' + gb(m[1]) : ' dolu') : '';
  }

  function line(name, value, image) {
    var l = el('div', 'line');
    if (image) {
      if (!images[image]) { images[image] = el('img'); images[image].alt = ''; images[image].onerror = function () { this.style.visibility = 'hidden'; }; images[image].src = image; }
      l.appendChild(images[image]);
    }
    l.appendChild(el('b', '', value));
    l.appendChild(el('span', '', name));
    return l;
  }

  function drawSide() {
    var info = data.info, top = el('div', 'box'), pick = el('div', 'switch'), list = info.programs && info.programs[by];
    [['cpu', 'İşlemci'], ['memory', 'Bellek']].forEach(function (k) {
      var b = el('button', by === k[0] ? 'on' : '', k[1]);
      b.setAttribute('aria-pressed', String(by === k[0]));
      b.addEventListener('click', function () { by = k[0]; drawSide(); }, false);
      pick.appendChild(b);
    });
    top.appendChild(pick);
    top.appendChild(el('h3', '', 'En çok kullananlar'));
    if (!list || !list.length) top.appendChild(el('p', 'hint', 'Ölçülüyor…'));
    else list.forEach(function (p) { top.appendChild(line(p.name, by === 'cpu' ? '%' + String(p.cpu).replace('.', ',') : memory(p.memory), p.image)); });

    var rest = el('div', 'box');
    rest.appendChild(el('h3', '', 'Disk, ağ ve pil'));
    (info.disks || []).forEach(function (d) { rest.appendChild(line(d.name + ' diski', gb(d.free) + ' boş')); });
    rest.appendChild(line('İndirme', speed(info.down)));
    rest.appendChild(line('Yükleme', speed(info.up)));
    if (info.battery) rest.appendChild(line(info.battery.plugged ? 'Pil, prize takılı' : 'Pil', '%' + info.battery.percent));
    liveEl.innerHTML = '';
    liveEl.appendChild(top); liveEl.appendChild(rest);
    drawAlert();
  }

  // Uyarı kutusu her ölçümde yeniden kurulmaz ki açık liste kapanmasın.
  var liveEl, alertEl, limits;
  function buildAlert() {
    liveEl = el('div'); alertEl = el('div', 'box'); limits = {};
    alertEl.hidden = true;
    alertEl.appendChild(el('h3', '', 'Sıcaklık uyarısı'));
    [['cpu', 'İşlemci', [80, 85, 90, 95, 98]], ['gpu', 'Ekran kartı', [70, 75, 80, 85, 90]]].forEach(function (k) {
      var row = el('div', 'line limit'), s = el('select');
      s.setAttribute('aria-label', k[1] + ' uyarı sınırı');
      s.addEventListener('change', function () {
        var send = { cpu: +limits.cpu.input.value, gpu: +limits.gpu.input.value };
        P.call('POST', '/api/alert', send, function (status, d) {
          P.note(status === 200 ? 'Kaydedildi' : d.error || 'Bilgisayara ulaşılamıyor, kaydedilmedi.');
          if (status === 200) data.alert = send;
          limits.cpu.shown = limits.gpu.shown = null;
          drawAlert();
        });
      }, false);
      row.appendChild(s); row.appendChild(el('span', '', k[1]));
      alertEl.appendChild(row);
      limits[k[0]] = { row: row, input: s, steps: k[2], shown: null };
    });
    alertEl.appendChild(el('p', 'hint', 'Sıcaklık 10 saniye bu sınırda kalırsa açık olan her panelde uyarı çıkar.'));
    side.innerHTML = '';
    side.appendChild(liveEl); side.appendChild(alertEl);
  }
  function drawAlert() {
    var any = false;
    ['cpu', 'gpu'].forEach(function (k) {
      var l = limits[k], now = data.alert[k], has = data.series[k + '-temp'].past.some(function (v) { return v != null; });
      l.row.hidden = !has;
      any = any || has;
      if (l.shown === now || document.activeElement === l.input && l.shown !== null) return;
      l.shown = now;
      l.input.innerHTML = '';
      var steps = l.steps.slice();
      if (now && steps.indexOf(now) < 0) steps.push(now); // dosyadan verilmiş ara değer
      [0].concat(steps.sort(function (a, b) { return a - b; })).forEach(function (v) {
        var o = el('option', '', v ? v + '°' : 'Kapalı');
        o.value = v; o.selected = v === now;
        l.input.appendChild(o);
      });
    });
    alertEl.hidden = !any;
  }

  function load() {
    clearTimeout(timer);
    if (!open) return;
    P.call('GET', '/api/pc', null, function (status, d) {
      if (!open) return;
      clearTimeout(timer);
      timer = setTimeout(load, data ? 2000 : 600);
      if (status === 401) return P.showPair();
      if (status !== 200) return P.note(d.error || 'Bilgisayara ulaşılamıyor.');
      if (!d.info) return; // ilk ölçüm sürüyor
      data = d;
      TILES.forEach(function (t) { tiles[t[0]].update(d.series[t[0]], d.info, d); });
      drawSide();
    });
  }

  function close() { open = false; clearTimeout(timer); box.hidden = true; }

  function show() {
    if (open) return;
    open = true; data = null; tiles = {};
    tilesEl.innerHTML = ''; buildAlert();
    TILES.forEach(function (t) { tiles[t[0]] = tile(t); tilesEl.appendChild(tiles[t[0]].root); });
    box.hidden = false;
    box.scrollTop = 0;
    load();
  }

  document.getElementById('pcOpen').addEventListener('click', show, false);
  document.getElementById('pcClose').addEventListener('click', close, false);
  window.DeckPc = { open: show, close: close, chart: function (id) { return tile(TILES.filter(function (t) { return t[0] === id; })[0]); } };
})();
