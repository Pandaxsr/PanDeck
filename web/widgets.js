// Sayfalara konan widget'lar. app.js gibi ES5 ile yazıldı.
// Her widget kendi kutusuna sığar: fit(en, boy) ölçü değişince, update(veri) yeni veri gelince çağrılır.
(function () {
  'use strict';
  var P = window.DeckPanel;
  var DAYS = ['Pazar', 'Pazartesi', 'Salı', 'Çarşamba', 'Perşembe', 'Cuma', 'Cumartesi'];
  var MONTHS = ['Ocak', 'Şubat', 'Mart', 'Nisan', 'Mayıs', 'Haziran', 'Temmuz', 'Ağustos', 'Eylül', 'Ekim', 'Kasım', 'Aralık'];
  var CLOUD = 'M7 18.500a4 4 0 0 1-.500-7.960 5.500 5.500 0 0 1 10.700-1A4.500 4.500 0 0 1 17 18.500z';
  var HIGH = 'M7 15a3.700 3.700 0 0 1-.400-7.380 5.200 5.200 0 0 1 10.200-.9A4.200 4.200 0 0 1 17 15z';
  var SKY = {
    sun: '<circle cx="12" cy="12" r="4"/><path d="M12 3v2M12 19v2M3 12h2M19 12h2M5.600 5.600L7 7M17 17l1.400 1.400M5.600 18.400L7 17M17 7l1.400-1.400"/>',
    moon: '<path d="M19.500 14.500A8 8 0 0 1 9.500 4.500a8 8 0 1 0 10 10z"/>',
    cloud: '<path d="' + CLOUD + '"/>',
    part: '<path d="M8.500 5.500V4M4.600 7.100l-1-1M12.400 7.100l1-1M5 11a3.700 3.700 0 0 1 6.500-3"/><path d="M9 19.500a3.300 3.300 0 0 1-.300-6.580 4.600 4.600 0 0 1 8.900-.8A3.700 3.700 0 0 1 17.500 19.500z"/>',
    rain: '<path d="' + HIGH + 'M8.500 18l-1 2.500M12.500 18l-1 2.500M16.500 18l-1 2.500"/>',
    snow: '<path d="' + HIGH + 'M8 19h.010M12 18.500h.010M16 19h.010M10 21h.010M14 21h.010"/>',
    storm: '<path d="' + HIGH + 'M12.500 15l-2.500 3.500h3.500L11 22"/>',
    fog: '<path d="' + HIGH + 'M5 18h14M7.500 21h9"/>'
  };
  var SOUND = '<path d="M4 9.500v5h3.500L12 18.500v-13L7.500 9.500zM15.200 9a4.200 4.200 0 0 1 0 6M17.800 6.500a7.800 7.800 0 0 1 0 11"/>';

  // ad, açıklama, simge, ilk boyut, en küçük boyut
  var KINDS = {
    saat: { name: 'Saat', text: 'Saat ve tarih', icon: 'clock', size: [2, 1], min: [1, 1] },
    hava: { name: 'Hava durumu', text: 'Şehrinin havası ve tahmin', icon: 'cloud', size: [2, 1], min: [1, 1] },
    muzik: { name: 'Çalan şarkı', text: 'Kapak, ad ve kontroller', icon: 'music', size: [2, 2], min: [2, 1] },
    ses: { name: 'Ses', text: 'Genel ses veya bütün programlar', icon: 'volume-up', size: [2, 1], min: [2, 1] },
    liste: { name: 'Yapılacaklar', text: 'Dokun, işaretle', icon: 'list', size: [2, 2], min: [2, 1] },
    sayac: { name: 'Odak sayacı', text: 'Süre bitince haber verir', icon: 'timer', size: [2, 1], min: [2, 1] },
    sistem: { name: 'Bilgisayar özeti', text: 'İşlemci, ekran kartı, bellek', icon: 'desktop', size: [2, 1], min: [2, 1] },
    olcum: { name: 'Ölçüm grafiği', text: 'Tek değer, son 5 dakika', icon: 'pulse', size: [2, 1], min: [1, 1] },
    takvim: { name: 'Takvim', text: 'Bu ay', icon: 'calendar', size: [2, 2], min: [2, 2] },
    bosluk: { name: 'Boşluk', text: 'Tuşların arasını açar', icon: 'deselect', size: [1, 1], min: [1, 1] }
  };

  function el(tag, cls, text) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    if (text != null) e.appendChild(document.createTextNode(text));
    if (tag === 'button') e.type = 'button';
    return e;
  }
  function put(e, text) { if (e.textContent !== text) e.textContent = text; }
  function px(e, size) { e.style.fontSize = Math.round(size) + 'px'; }
  function draw(paths) { return '<svg viewBox="0 0 24 24" aria-hidden="true">' + paths + '</svg>'; }
  function two(n) { return (n < 10 ? '0' : '') + n; }
  function clamp(v, lo, hi) { return Math.max(lo, Math.min(hi, v)); }
  // Kaydırılan veya sürüklenen parça sayfayı çevirmesin.
  function own(e) { ['touchstart', 'touchmove'].forEach(function (t) { e.addEventListener(t, function (x) { x.stopPropagation(); }, false); }); }
  function fail(status, d) { if (status === 401) P.showPair(); else P.note(d.error || 'Bilgisayara ulaşılamıyor.'); }

  // ---------- Widget'lar ----------
  var MAKE = {};

  MAKE.saat = function (box, b) {
    var time = el('div', 'big'), date = el('div', 'soft'), hands = null;
    if (b.option === 'ibre') {
      var s = '<svg viewBox="0 0 100 100" aria-hidden="true">', i;
      for (i = 0; i < 12; i++) s += '<path class="tick" transform="rotate(' + i * 30 + ' 50 50)" d="M50 5v' + (i % 3 ? 4 : 8) + '"/>';
      time.className = 'dial';
      time.innerHTML = s + '<path class="hand" d="M50 53V27"/><path class="hand" d="M50 53V14"/><path class="second" d="M50 57V11"/><circle class="pin" cx="50" cy="50" r="2.600"/></svg>';
      hands = time.querySelectorAll('.hand, .second');
    }
    box.appendChild(time); box.appendChild(date);
    return {
      fit: function (w, h) {
        var room = h > 104, size;
        date.hidden = !room;
        if (hands) { size = Math.min(w - 20, h - (room ? 52 : 16)); time.style.width = time.style.height = size + 'px'; px(date, clamp(h * .1, 13, 20)); }
        else { size = Math.min(h * (room ? .46 : .6), w * (b.option === 'saniye' ? .22 : .34)); px(time, size); px(date, clamp(size * .27, 13, 26)); }
      },
      tick: function (now) {
        put(date, now.getDate() + ' ' + MONTHS[now.getMonth()] + ' ' + DAYS[now.getDay()]);
        if (!hands) return put(time, two(now.getHours()) + ':' + two(now.getMinutes()) + (b.option === 'saniye' ? ':' + two(now.getSeconds()) : ''));
        [now.getHours() % 12 * 30 + now.getMinutes() / 2, now.getMinutes() * 6 + now.getSeconds() / 10, now.getSeconds() * 6].forEach(function (a, i) { hands[i].setAttribute('transform', 'rotate(' + a + ' 50 50)'); });
      }
    };
  };

  MAKE.takvim = function (box) {
    var head = el('div', 'head'), grid = el('div', 'days'), shown = '';
    box.appendChild(head); box.appendChild(grid);
    return {
      fit: function (w, h) { px(grid, clamp(Math.min(w / 7 * .42, (h - 48) / 7 * .56), 10, 20)); },
      tick: function (now) {
        if (shown === now.toDateString()) return;
        shown = now.toDateString();
        put(head, MONTHS[now.getMonth()] + ' ' + now.getFullYear());
        grid.innerHTML = '';
        var skip = (new Date(now.getFullYear(), now.getMonth(), 1).getDay() + 6) % 7, last = new Date(now.getFullYear(), now.getMonth() + 1, 0).getDate(), i;
        ['Pt', 'Sa', 'Ça', 'Pe', 'Cu', 'Ct', 'Pz'].forEach(function (d) { grid.appendChild(el('span', 'soft', d)); });
        for (i = 0; i < skip; i++) grid.appendChild(el('span', '', '\u00a0'));
        for (i = 1; i <= last; i++) grid.appendChild(el('span', i === now.getDate() ? 'today' : '', String(i)));
        for (i = 0; i < grid.children.length; i++) grid.children[i].style.height = 100 / Math.ceil((skip + last) / 7 + 1) + '%';
      }
    };
  };

  function sky(code, day) {
    if (code < 2) return day === false ? ['moon', 'Açık'] : ['sun', 'Güneşli'];
    if (code === 2) return ['part', 'Parçalı bulutlu'];
    if (code === 3) return ['cloud', 'Bulutlu'];
    if (code < 50) return ['fog', 'Sisli'];
    if (code < 60) return ['rain', 'Çiseleyen yağmur'];
    if (code < 70) return ['rain', 'Yağmurlu'];
    if (code < 80) return ['snow', 'Karlı'];
    if (code < 85) return ['rain', 'Sağanak'];
    if (code < 90) return ['snow', 'Kar sağanağı'];
    return ['storm', 'Fırtınalı'];
  }
  MAKE.hava = function (box, b) {
    var city = b.option.split('|')[0], head = el('div', 'head', city || 'Hava durumu'), now = el('div', 'now'), more = el('div', 'soft more'), days = el('div', 'week'), size = [0, 0], data = null;
    [head, now, more, days].forEach(function (e) { box.appendChild(e); });
    function paint() {
      var w = size[0], h = size[1], d = data;
      now.innerHTML = days.innerHTML = '';
      head.hidden = h < 84;
      if (!d || d.temp == null) {
        more.hidden = false;
        return put(more, !city ? 'Şehrini Düzenle\'den seç.' : d && d.error ? d.error : 'Alınıyor…');
      }
      var s = sky(d.code, d.day), big = clamp(Math.min(h * (h > 230 ? .24 : .36), w * .26), 26, 88);
      now.innerHTML = draw(SKY[s[0]]);
      now.firstChild.style.width = now.firstChild.style.height = Math.round(big * 1.05) + 'px';
      now.appendChild(el('b', '', d.temp + '°'));
      if (w > 230) now.appendChild(el('span', '', s[1]));
      px(now.children[1], big);
      more.hidden = h < 138;
      put(more, w > 230 ? 'Hissedilen ' + d.feels + '°, rüzgâr ' + d.wind + ' km/sa, nem %' + d.humidity : 'Hissedilen ' + d.feels + '°');
      days.hidden = h < 230;
      d.days.slice(1, w > 230 ? 5 : 3).forEach(function (x, i, all) {
        var c = el('div'), at = new Date(x.date.slice(0, 4), x.date.slice(5, 7) - 1, x.date.slice(8, 10));
        c.style.width = 100 / all.length + '%';
        c.innerHTML = draw(SKY[sky(x.code)[0]]);
        c.insertBefore(el('span', 'soft', DAYS[at.getDay()].slice(0, 3)), c.firstChild);
        c.appendChild(el('b', '', x.max + '° / ' + x.min + '°'));
        days.appendChild(c);
      });
    }
    return { fit: function (w, h) { size = [w, h]; paint(); }, needs: city && b.id ? 'weather' : null, update: function (d) { data = d; paint(); } };
  };

  MAKE.muzik = function (box) {
    var art = el('div', 'cover'), side = el('div', 'side'), title = el('div', 'title'), artist = el('div', 'soft'), keys = el('div', 'keys');
    var song = null, shown = null, busy = false, hold = 0, buttons = {};
    side.appendChild(title); side.appendChild(artist); side.appendChild(keys);
    box.appendChild(art); box.appendChild(side);
    [['prev', 'Önceki'], ['toggle', 'Oynat veya duraklat'], ['next', 'Sonraki']].forEach(function (k) {
      var c = buttons[k[0]] = el('button', k[0]);
      c.setAttribute('aria-label', k[1]);
      c.addEventListener('click', function () { act(k[0]); }, false);
      keys.appendChild(c);
    });
    function act(action) {
      if (busy || !song) return;
      busy = true;
      if (action === 'toggle') { song.playing = !song.playing; hold = Date.now() + 1200; paint(); }
      P.call('POST', '/api/song', { app: song.app, action: action }, function (status, d) {
        busy = false;
        if (status !== 200) { hold = 0; fail(status, d); }
        soon('mixer', 300);
      });
    }
    function wash(c) { box.style.backgroundColor = c && c !== P.gray ? P.hsl(c, 38, 18) : ''; }
    function paint() {
      var s = song, image = s && s.image;
      put(title, s ? s.title || s.artist : 'Çalan şarkı yok');
      put(artist, s ? s.title && s.artist || '' : 'Müzik açınca burada görünür');
      buttons.prev.innerHTML = draw(P.icons.prev); buttons.next.innerHTML = draw(P.icons.next);
      buttons.toggle.innerHTML = draw(P.icons[s && s.playing ? 'pause' : 'start']);
      ['prev', 'toggle', 'next'].forEach(function (k) { buttons[k].disabled = !s || !s[k]; });
      if (shown === (image || '')) return;
      shown = image || '';
      wash(null);
      art.innerHTML = draw(P.icons.music);
      if (!image) return;
      var img = el('img'); img.alt = '';
      img.onerror = function () { art.innerHTML = draw(P.icons.music); };
      img.src = image;
      P.sample(img, function (c) { if (shown === image) wash(c); });
      art.innerHTML = ''; art.appendChild(img);
    }
    paint();
    return {
      needs: 'mixer',
      fit: function (w, h) {
        var tall = h > 200 && h > w * .62, size = tall ? Math.min(w - 24, h - 154) : Math.min(h - 24, w * .44, Math.max(70, w - 194)), few = !tall && w - size < 188, tiny = !tall && h < 112;
        box.className = 'widget w-muzik' + (tall ? ' tall' : '') + (few ? ' few' : '') + (h < 118 ? ' low' : '') + (tall && w < 200 || !tall && w - size < 215 ? ' slim' : '') + (tiny ? ' tiny' : '');
        art.style.width = art.style.height = Math.round(size) + 'px';
        art.style.marginTop = tall ? '' : Math.round((h - 24 - size) / 2) + 'px';
        px(title, clamp(Math.min(w * .062, h * .11), 15, 28));
      },
      update: function (d) {
        var s = d.song;
        if (s && song && Date.now() < hold && s.app === song.app && s.playing !== song.playing) return;
        song = s; paint();
      }
    };
  };

  MAKE.ses = function (box, b) {
    var rows = {}, order = null, height = 0, inner = 0;
    function lay() {
      var n = box.children.length, i, h = Math.floor(Math.min(92, inner / Math.max(1, Math.min(n, Math.floor(inner / 62)))));
      for (i = 0; i < n; i++) { box.children[i].style.height = h + 'px'; box.children[i].hidden = (i + 1) * h > inner + 1; }
      box.style.paddingTop = Math.round((height - Math.min(n, Math.floor(inner / h) || 1) * h) / 2) + 'px';
    }
    return {
      needs: 'mixer',
      fit: function (w, h) { height = h; inner = h - 12; box.className = 'widget w-ses' + (w < 300 ? ' slim' : ''); lay(); },
      update: function (d) {
        var all = [{ id: 'genel', name: 'Genel ses', volume: d.master.volume, muted: d.master.muted }].concat(b.option === 'hepsi' ? d.apps : []);
        var ids = all.map(function (a) { return a.id; }).join();
        if (ids !== order) {
          if (box.querySelector('.held')) return; // sürüklenen satır yerinden oynamasın
          order = ids;
          var old = rows;
          rows = {}; box.innerHTML = '';
          all.forEach(function (a) {
            var r = rows[a.id] = old[a.id] || window.DeckMixer.row(a);
            if (!old[a.id]) own(r.line.querySelector('.track'));
            box.appendChild(r.line);
          });
          lay();
        }
        all.forEach(function (a) { rows[a.id].update(a); });
      }
    };
  };

  var METER = [['cpu', 'İşlemci', 'cpu-temp'], ['gpu', 'Ekran kartı', 'gpu-temp'], ['ram', 'Bellek', null], ['vram', 'Ekran belleği', null]];
  MAKE.sistem = function (box) {
    var rows = METER.map(function (m) {
      var r = el('div', 'row'), name = el('span', 'name', m[1]), value = el('b'), temp = el('span', 'temp'), track = el('div', 'track'), fill = el('i');
      fill.style.backgroundColor = P.metricColor(m[0]);
      track.appendChild(fill);
      r.appendChild(value); r.appendChild(temp); r.appendChild(name); r.appendChild(track);
      box.appendChild(r);
      return { root: r, value: value, temp: temp, fill: fill, m: m };
    });
    box.addEventListener('click', function () { window.DeckPc.open(); }, false);
    return {
      needs: 'pc',
      fit: function (w, h) {
        var n = clamp(Math.floor((h - 16) / 38), 1, 4), each = Math.min(64, (h - 16) / n);
        rows.forEach(function (r, i) { r.root.hidden = i >= n; r.root.style.height = each + 'px'; px(r.root, clamp(Math.min(each * .36, w * .074), 13, 19)); });
        box.style.paddingTop = Math.round((h - each * n) / 2) + 'px';
      },
      update: function (d) {
        rows.forEach(function (r) {
          var s = d.series[r.m[0]], t = r.m[2] && d.series[r.m[2]];
          put(r.value, P.reading(r.m[0], s.now));
          r.fill.style.width = clamp(s.now || 0, 0, 100) + '%';
          put(r.temp, t && t.now != null ? t.now + '°' : '');
          r.temp.className = 'temp ' + (t ? t.level : '');
        });
      }
    };
  };

  MAKE.olcum = function (box, b) {
    var chart = window.DeckPc.chart(b.option);
    box.appendChild(chart.root);
    return {
      needs: 'pc',
      fit: function (w, h) {
        px(chart.root.querySelector('.big'), clamp(Math.min(h * .27, w * .26), 24, 56));
        box.className = 'widget w-olcum' + (h < 150 ? ' low' : '') + (h < 100 ? ' tiny' : '') + (w < 150 ? ' slim' : '');
      },
      update: function (d) { chart.update(d.series[b.option], d.info, d); }
    };
  };

  MAKE.liste = function (box) {
    var head = el('div', 'head'), title = el('span', '', 'Yapılacaklar'), add = el('button', 'add'), clean = el('button', 'clean', 'Bitenleri sil'), list = el('div', 'items'), shown = '', wide = true;
    add.innerHTML = draw('<path d="M12 5v14M5 12h14"/>');
    add.setAttribute('aria-label', 'Yapılacak ekle');
    head.appendChild(add); head.appendChild(clean); head.appendChild(title);
    box.appendChild(head); box.appendChild(list);
    own(list);
    clean.hidden = true;
    function send(change) { P.call('POST', '/api/todo', change, function (status, d) { if (status === 200) give('todo', d); else fail(status, d); }); }
    add.addEventListener('click', function () { ask('Ne eklensin?', 'Örneğin render al', function (text) { send({ op: 'add', text: text }); }); }, false);
    clean.addEventListener('click', function () { send({ op: 'clear' }); }, false);
    return {
      needs: 'todo',
      fit: function (w, h) {
        var low = h < 104; // başlığa yer kalmayınca yalnızca maddeler ve artı durur
        box.className = 'widget w-liste' + (low ? ' low' : '');
        list.style.height = Math.max(0, h - (low ? 16 : h < 150 ? 56 : 68)) + 'px';
        wide = w > 250;
      },
      update: function (d) {
        var key = JSON.stringify(d.items), done = d.items.filter(function (i) { return i.done; }).length;
        if (key === shown) return;
        shown = key;
        clean.hidden = !done || !wide;
        list.innerHTML = '';
        if (!d.items.length) list.appendChild(el('p', 'soft', 'Liste boş. Eklemek için artıya dokun.'));
        d.items.forEach(function (i) {
          var r = el('button', i.done ? 'done' : ''), mark = el('i');
          if (i.done) mark.innerHTML = draw('<path d="M6 12.500l4 4 8-9"/>');
          r.setAttribute('aria-pressed', String(i.done));
          r.appendChild(mark); r.appendChild(el('span', '', i.text));
          r.addEventListener('click', function () { send({ op: 'set', id: i.id, done: !i.done }); }, false);
          list.appendChild(r);
        });
      }
    };
  };

  // Sayaç bu cihazda sürer; sayfa değişse veya yenilense de kaldığı yerden devam eder.
  var timers = {}, sound = null;
  try { timers = JSON.parse(localStorage.getItem('deckTimers')) || {}; } catch (e) {}
  function keep() { try { localStorage.setItem('deckTimers', JSON.stringify(timers)); } catch (e) {} }
  function left(m) { var t = timers[m]; return !t ? m * 60000 : t.end ? Math.max(0, t.end - Date.now()) : t.left; }
  function wake() { // iPhone sesi yalnızca bir dokunuşla açtırır
    var A = window.AudioContext || window.webkitAudioContext;
    if (!sound && A) try { sound = new A(); } catch (e) {}
    if (sound && sound.resume) sound.resume();
  }
  function ring() {
    if (!sound) return;
    [0, .35, .7].forEach(function (at) {
      var o = sound.createOscillator(), g = sound.createGain(), t = sound.currentTime + at;
      o.frequency.value = 880; o.connect(g); g.connect(sound.destination);
      g.gain.setValueAtTime(.0001, t); g.gain.linearRampToValueAtTime(.25, t + .02); g.gain.linearRampToValueAtTime(.0001, t + .28);
      o.start(t); o.stop(t + .3);
    });
  }
  function expire() {
    for (var m in timers) if (timers[m].end && timers[m].end <= Date.now()) {
      var late = Date.now() - timers[m].end;
      timers[m] = { left: 0 }; keep();
      if (late < 60000) { ring(); P.note(m + ' dakika doldu.'); }
    }
  }
  MAKE.sayac = function (box, b) {
    var m = b.option, time = el('div', 'big'), track = el('div', 'track'), fill = el('i'), keys = el('div', 'keys'), go = el('button', 'main'), reset = el('button'), was = '';
    track.appendChild(fill); keys.appendChild(go); keys.appendChild(reset);
    reset.innerHTML = draw(P.icons.undo); reset.setAttribute('aria-label', 'Sayacı sıfırla');
    [time, track, keys].forEach(function (e) { box.appendChild(e); });
    var long = m > 99;
    function tick() {
      var ms = left(m), s = Math.ceil(ms / 1000), on = !!(timers[m] && timers[m].end), state = on ? 'Duraklat' : ms <= 0 ? 'Yeniden' : ms < m * 60000 ? 'Sürdür' : 'Başlat';
      put(time, two(Math.floor(s / 60)) + ':' + two(s % 60));
      fill.style.width = 100 - ms / (m * 600) + '%';
      if (was !== state) { was = state; go.innerHTML = draw(P.icons[on ? 'pause' : 'start']); go.appendChild(el('span', '', state)); box.className = box.className.replace(/ over/, '') + (ms <= 0 ? ' over' : ''); }
    }
    go.addEventListener('click', function () {
      wake();
      var ms = left(m);
      timers[m] = timers[m] && timers[m].end ? { left: ms } : { end: Date.now() + (ms || m * 60000) };
      keep(); tick();
    }, false);
    reset.addEventListener('click', function () { delete timers[m]; keep(); tick(); }, false);
    return {
      fit: function (w, h) {
        var side = h < 150; // alçak kutuda düğmeler sayının yanına geçer
        box.className = 'widget w-sayac' + (side ? ' side' : '') + (side && w < 230 ? ' slim' : '') + (left(m) <= 0 ? ' over' : '');
        px(time, side && w < 230 ? clamp(w * (long ? .17 : .21), 24, 40) : side ? clamp(Math.min(h * .5, w * (long ? .17 : .2)), 26, 64) : clamp(Math.min((h - 90) * .72, w * .28), 34, 120));
      },
      tick: tick
    };
  };

  MAKE.bosluk = function () { return { fit: function () {} }; };

  // ---------- Kısa yazı sorma ----------
  var askEl = el('form'), askInput = el('input'), askTitle = el('h2'), askDone = null;
  askEl.id = 'ask'; askEl.hidden = true; askEl.setAttribute('autocomplete', 'off');
  (function () {
    var box = el('div', 'in'), ok = el('button', 'main', 'Ekle'), no = el('button', '', 'Vazgeç');
    askInput.type = 'text'; askInput.maxLength = 120; askTitle.id = 'askTitle'; askInput.setAttribute('aria-labelledby', 'askTitle');
    ok.type = 'submit';
    [askTitle, askInput, ok, no].forEach(function (e) { box.appendChild(e); });
    askEl.appendChild(box);
    document.body.appendChild(askEl);
    function close() { askInput.blur(); askEl.hidden = true; askDone = null; }
    no.addEventListener('click', close, false);
    askEl.addEventListener('click', function (e) { if (e.target === askEl) close(); }, false);
    askEl.addEventListener('submit', function (e) { e.preventDefault(); var t = askInput.value.replace(/^\s+|\s+$/g, ''), done = askDone; if (!t) return; close(); done(t); }, false);
  })();
  function ask(title, hint, done) { put(askTitle, title); askInput.value = ''; askInput.placeholder = hint; askDone = done; askEl.hidden = false; askInput.focus(); }

  // ---------- Veri ----------
  // Yalnızca açık sayfadaki widget'ların istediği bilgi sorulur; ekran kapalıyken hiçbiri sorulmaz.
  var SOURCES = { mixer: ['/api/mixer', 1500], pc: ['/api/pc', 2000], todo: ['/api/todo', 5000] };
  var active = [], jobs = {}, clockTimer = null;

  function give(name, d) { active.forEach(function (a) { if (a.w.needs === name) a.w.update(d); }); }
  function soon(key, ms) { if (!jobs[key]) return; clearTimeout(jobs[key].timer); jobs[key].timer = setTimeout(jobs[key].run, ms); }
  function job(key, url, every, take) {
    if (jobs[key]) return;
    var j = jobs[key] = { timer: null, run: function () {
      if (document.hidden) return soon(key, 2000);
      P.call('GET', url, null, function (status, d) {
        if (jobs[key] !== j) return;
        if (status === 401) return P.showPair();
        if (status === 200) take(d);
        soon(key, status === 200 ? every(d) : 4000);
      });
    } };
    j.run();
  }
  function tick() { var now = new Date(); active.forEach(function (a) { if (a.w.tick) a.w.tick(now); }); }

  function use(list) {
    for (var k in jobs) clearTimeout(jobs[k].timer);
    jobs = {}; active = list;
    clearInterval(clockTimer);
    if (list.some(function (a) { return a.w.tick; })) { clockTimer = setInterval(tick, 500); tick(); }
    list.forEach(function (a) {
      var n = a.w.needs;
      if (n === 'weather') job('weather' + a.b.id, '/api/weather?id=' + a.b.id, function (d) { return d.wait ? 1000 : 300000; }, a.w.update);
      else if (n) job(n, SOURCES[n][0], function (d) { return n === 'pc' && !d.info ? 600 : SOURCES[n][1]; }, function (d) { if (n !== 'pc' || d.info) give(n, d); });
    });
  }

  function make(b) {
    var box = el('div', 'widget w-' + b.widget);
    var w = MAKE[b.widget](box, b);
    return { root: box, b: b, w: w, fit: w.fit };
  }

  setInterval(expire, 500);
  window.DeckWidgets = { make: make, use: use, kinds: KINDS };
})();
