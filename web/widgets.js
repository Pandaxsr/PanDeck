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
    not: { name: 'Hızlı not', text: 'Bütün cihazlarda aynı not', icon: 'text', size: [2, 2], min: [2, 1] },
    obs: { name: 'OBS durumu', text: 'Kayıt, sahne, mikrofon', icon: 'record', size: [2, 1], min: [2, 1] },
    sesli: { name: 'Micup kanalları', text: 'Seste kimler var, dokun gir', icon: 'headphones', size: [4, 4], min: [2, 2] },
    gonder: { name: 'Bilgisayara gönder', text: 'Fotoğraf, dosya, yazı ve bağlantı', icon: 'paste', size: [4, 2], min: [2, 2] },
    fare: { name: 'Dokunmatik fare', text: 'İmleç, tıklama, kaydırma, yazı', icon: 'mouse', size: [4, 4], min: [2, 2] },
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
        put(date, day(now));
        if (!hands) return put(time, two(now.getHours()) + ':' + two(now.getMinutes()) + (b.option === 'saniye' ? ':' + two(now.getSeconds()) : ''));
        [now.getHours() % 12 * 30 + now.getMinutes() / 2, now.getMinutes() * 6 + now.getSeconds() / 10, now.getSeconds() * 6].forEach(function (a, i) { hands[i].setAttribute('transform', 'rotate(' + a + ' 50 50)'); });
      }
    };
  };

  // Bekleme ekranı da kullanır.
  function day(now) { return now.getDate() + ' ' + MONTHS[now.getMonth()] + ' ' + DAYS[now.getDay()]; }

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
    if (!city) box.addEventListener('click', function () { if (window.DeckEdit) window.DeckEdit.widget(b.id); }, false);
    function paint() {
      var w = size[0], h = size[1], d = data;
      now.innerHTML = days.innerHTML = '';
      head.hidden = h < 84;
      if (!d || d.temp == null) {
        more.hidden = false;
        return put(more, !city ? window.DeckEdit ? 'Şehrini seçmek için dokun.' : 'Şehrini Düzenle\'den seç.' : d && d.error ? d.error : 'Alınıyor…');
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
    function wash(c) { box.style.backgroundColor = c && c !== P.gray ? P.hsl(c, 38, P.pale() ? 88 : 18) : ''; }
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
        box.className = 'widget w-muzik' + (tall ? ' tall' : '') + (few ? ' few' : '') + (h < 118 ? ' low' : '') + (tall && w < 200 || !tall && w - size < 215 ? ' slim' : '') + (tiny ? ' tiny' : '') + (!tall && !tiny && w < 180 ? ' bare' : '');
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
    var rows = {}, order = null, height = 0, inner = 0, tight = false, vertical = false, columns = 1;
    function brief() { if (rows.genel) put(rows.genel.line.querySelector('.name'), tight > 1 ? '' : tight ? 'Ses' : 'Genel ses'); } // dar kutuda uzun ad kesilmesin
    function lay() {
      var n = box.children.length, i, h = Math.floor(Math.min(92, inner / Math.max(1, Math.min(n, Math.floor(inner / 62)))));
      if (vertical) {
        box.style.paddingTop = '0';
        box.style.overflowY = '';
        for (i = 0; i < n; i++) {
          var line = box.children[i], track = line.querySelector('.track'), fill = line.querySelector('.fill');
          line.hidden = false;
          line.style.height = '100%';
          line.style.width = (100 / Math.min(n, columns)) + '%';
          track.setAttribute('aria-orientation', 'vertical');
          fill.style.height = fill.getAttribute('data-level') + '%';
        }
        return;
      }
      h = Math.max(Math.min(56, inner), h);
      for (i = 0; i < n; i++) {
        box.children[i].style.height = h + 'px';
        box.children[i].hidden = false;
      }
      box.style.paddingTop = Math.max(0, Math.round((height - n * h) / 2)) + 'px';
      box.style.overflowY = n * h > height ? '' : 'hidden'; // sığıyorsa kaydırma çubuğu çıkmaz
    }
    return {
      needs: 'mixer',
      fit: function (w, h) {
        var was = vertical;
        vertical = w >= 245 && h >= 235 && (b.option === 'hepsi' || h > w); // tek ses geniş kutuda yatay daha rahat
        columns = Math.max(1, Math.min(5, Math.floor(w / 95)));
        if (was && !vertical) Array.prototype.forEach.call(box.children, function (line) {
          line.style.width = '';
          line.querySelector('.track').setAttribute('aria-orientation','horizontal');
          line.querySelector('.fill').style.height = '';
        });
        height = h; inner = h - 12; tight = w < 160 ? 2 : w < 200 ? 1 : 0;
        brief(); box.className = 'widget w-ses' + (vertical ? (h < 375 ? ' console-mix low' : ' console-mix') : w < 300 ? ' slim' : ''); lay();
      },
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
        brief();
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
    box.addEventListener('click', function () { if (window.DeckPc) window.DeckPc.open(); }, false);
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

  // Yazı durunca kaydedilir. Aynı anda başka cihazda da değiştiyse iki yazının satırları birleşir.
  MAKE.not = function (box) {
    var head = el('div', 'head', 'Hızlı not'), text = el('textarea'), rev = 0, saved = '', timer = null, sending = false, ready = false;
    text.maxLength = 4000; text.placeholder = 'Aklına geleni yaz…'; text.setAttribute('aria-label', 'Hızlı not'); text.spellcheck = false; text.disabled = true;
    box.appendChild(head); box.appendChild(text);
    own(text);
    function merge(mine, other) {
      var have = mine.split('\n');
      return mine.concat(other.split('\n').filter(function (l) { return l && have.indexOf(l) < 0; }).map(function (l) { return '\n' + l; }).join('')).slice(0, 4000);
    }
    function later(ms) { clearTimeout(timer); timer = setTimeout(save, ms); }
    function save() {
      clearTimeout(timer);
      if (!ready || sending || text.value === saved) return;
      var now = text.value;
      sending = true;
      P.call('POST', '/api/not', { text: now, rev: rev }, function (status, d) {
        sending = false;
        if (status === 200) { rev = d.rev; saved = now; if (text.value !== now) later(300); }
        else if (status === 409) { rev = d.rev; saved = d.text; text.value = merge(text.value, d.text); later(50); }
        else { if (status !== 0) fail(status, d); later(5000); }
      });
    }
    text.addEventListener('input', function () { later(700); }, false);
    text.addEventListener('blur', save, false);
    return {
      needs: 'not',
      fit: function (w, h) { var low = h < 104; head.hidden = low; text.style.height = Math.max(20, h - (low ? 20 : 52)) + 'px'; },
      update: function (d) {
        if (sending || ready && (d.rev < rev || text.value !== saved)) return; // yazılan yazı ezilmesin
        rev = d.rev; saved = d.text; ready = true; text.disabled = false;
        if (text.value !== d.text) text.value = d.text;
      }
    };
  };

  MAKE.obs = function (box) {
    var top = el('div', 'now'), dot = el('i'), time = el('b', '', 'OBS'), scene = el('div', 'scene', 'Bakılıyor…'), more = el('div', 'soft');
    top.appendChild(dot); top.appendChild(time);
    [top, scene, more].forEach(function (e) { box.appendChild(e); });
    return {
      needs: 'obs',
      fit: function (w, h) {
        var size = clamp(Math.min(h * .27, w * .13), 20, 52);
        more.hidden = h < 84;
        px(top, size); px(scene, clamp(size * .55, 14, 22)); px(more, clamp(size * .42, 13, 17));
        box.className = 'widget w-obs' + (h > 130 ? ' roomy' : '');
      },
      update: function (d) {
        var run = d.open && (d.stream || d.record), on = !!run && !(d.paused && !d.stream);
        dot.className = d.stream ? 'live' : on ? 'rec' : '';
        put(time, !d.open ? 'OBS kapalı' : d.stream ? 'Yayın ' + d.stream : d.record ? d.record : 'Kayıt yok');
        scene.hidden = !d.open;
        put(scene, d.scene || '–');
        var parts = d.open ? [] : [d.off ? 'OBS ayarlarında WebSocket sunucusunu aç.' : 'Açılınca kayıt süresi ve sahne burada görünür.'];
        if (d.open) {
          if (d.record && d.paused) parts.push('Kayıt duraklatıldı');
          if (d.stream && d.record) parts.push('Kayıt ' + d.record);
          if (d.muted != null) parts.push(d.muted ? 'Mikrofon kapalı' : 'Mikrofon açık');
          if (run) parts.push(d.lost ? 'Düşen kare %' + String(d.lost).replace('.', ',') : 'Düşen kare yok');
        }
        put(more, parts.join(', '));
        more.className = 'soft' + (d.open ? '' : ' wrap') + (d.open && run && (d.lost >= 1 || d.muted) ? ' bad' : '');
      }
    };
  };

  // Micup'taki ses kanalları: dolu olanlar içindekilerle birer kart, boş olanlar altta düğme. Dokununca o kanala girilir.
  MAKE.sesli = function (box) {
    var head = el('div', 'head'), bar = el('div', 'acts'), list = el('div', 'items'), shown = null, busy = null, data = null, wide = 1, high = 0, tight = false;
    box.appendChild(head); box.appendChild(bar); box.appendChild(list);
    // Ses düğmeleri: istenen durum gönderilir, Micup'ta gerçekten değişince düğme değişir.
    function act(what, on) {
      if (busy) return;
      busy = what; paint();
      P.call('POST', '/api/sesli', { set: what, on: on }, function (status, d) {
        busy = null;
        if (status === 200) give('sesli', d.view); else fail(status, d);
        paint(); soon('sesli', 300);
      });
    }
    function acts(d) {
      bar.innerHTML = '';
      var all = [];
      if (d.mic != null) all.push(['mic', d.mic ? 'mic' : 'mic-off', tight ? d.mic ? 'Mikrofon' : 'Kapalı' : d.mic ? 'Mikrofon açık' : 'Mikrofon kapalı', !d.mic, d.mic, 'Mikrofon']);
      if (d.ear != null) all.push(['ear', 'headphones', tight && d.ear ? 'Ses' : d.ear ? 'Ses açık' : 'Ses kapalı', !d.ear, d.ear, 'Ses']);
      if (d.leave) all.push(['here', 'leave', 'Ayrıl', false, true]);
      bar.hidden = !all.length || high < 260;
      list.style.height = Math.max(0, high - (bar.hidden ? 60 : 124)) + 'px';
      all.forEach(function (a) {
        var s = el('span', 'act'), b = el('button', a[3] ? 'off' : a[0] === 'here' ? 'go' : '');
        s.style.width = 100 / all.length + '%';
        b.innerHTML = draw(P.icons[a[1]]);
        b.appendChild(el('span', '', busy === a[0] ? 'Bekle…' : a[2]));
        b.setAttribute('aria-label', a[0] === 'here' ? 'Kanaldan ayrıl' : a[5] + (a[4] ? ' açık, kapat' : ' kapalı, aç'));
        b.disabled = !!busy;
        b.addEventListener('click', function () { act(a[0], !a[4]); }, false);
        s.appendChild(b); bar.appendChild(s);
      });
    }
    own(list);
    function person(p) {
      var r = el('div', 'who'), marks = el('span', 'marks'), said = [];
      [['deaf', 'headphones', 'sağırlaştırılmış'], ['muted', 'mic-off', 'mikrofonu kapalı'], ['camera', 'camera', 'kamerası açık'], ['live', 'stream', 'yayında']].forEach(function (m) {
        if (!p[m[0]] || m[0] === 'muted' && p.deaf) return;
        var i = el('i', m[0]);
        i.innerHTML = draw(P.icons[m[1]]); marks.appendChild(i); said.push(m[2]);
      });
      if (said.length) { marks.setAttribute('role', 'img'); marks.setAttribute('aria-label', said.join(', ')); r.appendChild(marks); }
      var face = el('span', 'vface', (p.name.match(/[0-9A-Za-zÀ-ɏͰ-ӿ]/) || ['•'])[0].toUpperCase());
      face.setAttribute('aria-hidden', 'true');
      r.appendChild(face); r.appendChild(el('span', 'name', p.name));
      return r;
    }
    function join(c) {
      if (busy) return;
      busy = c.name + c.nth; paint();
      P.call('POST', '/api/sesli', { server: data.server, name: c.name, nth: c.nth }, function (status, d) {
        busy = null;
        if (status === 200) { P.note(c.name + ' kanalına girdin'); give('sesli', d.view); } else fail(status, d);
        paint(); soon('sesli', 300);
      });
    }
    function title(name, side, cls) {
      var t = el('div', 'vtop');
      if (side) t.appendChild(el('span', cls, side));
      t.appendChild(el('b', '', name));
      return t;
    }
    // Girilebilecek kanal: dolu ise kart, boş ise düğme.
    function room(c) {
      var wait = busy === c.name + c.nth, n = c.people.length, r = el('button', n ? 'vcard room' : 'room free', n ? null : wait ? 'Giriliyor…' : c.name);
      if (n) { r.appendChild(title(c.name, wait ? 'Giriliyor…' : n + ' kişi', 'count')); c.people.forEach(function (p) { r.appendChild(person(p)); }); }
      r.setAttribute('aria-label', c.name + ' kanalına gir, ' + (n ? c.people.map(function (p) { return p.name; }).join(', ') : 'boş'));
      r.disabled = !!busy;
      r.addEventListener('click', function () { join(c); }, false);
      return r;
    }
    function say(text) { put(head, 'Micup kanalları'); list.innerHTML = ''; list.appendChild(el('p', 'soft', text)); }
    function paint() {
      if (!data) return;
      var key = JSON.stringify([data, busy, wide, high, tight]);
      if (key === shown) return;
      shown = key;
      var d = data, at = list.scrollTop;
      acts(d);
      if (!d.open) return say(d.small ? 'Micup küçültülmüş. Bilgisayarda penceresini aç; başka pencerelerin arkasında kalabilir.' : d.tray ? 'Micup tepside. Bilgisayarda penceresini aç; başka pencerelerin arkasında kalabilir.' : 'Micup açık değil.');
      if (d.wait) return say('Micup okunuyor…');
      if (d.stuck) return say('Micup yanıt vermiyor.');
      put(head, d.server || 'Micup kanalları');
      list.innerHTML = '';
      var mine = d.channels.filter(function (c) { return c.here; })[0], cards = [];
      if (d.here) {
        var here = el('div', 'vcard here'), people = mine ? mine.people : d.here.with.map(function (n) { return { name: n }; });
        here.appendChild(title(d.here.channel, 'Buradasın', 'tag'));
        if (!mine) here.appendChild(el('div', 'soft', d.here.server + ' sunucusunda. Herkesi görmek için Micup\'ta o sunucuyu aç.'));
        people.forEach(function (p) { here.appendChild(person(p)); });
        cards.push([here, people.length + (mine ? 0 : 1)]);
      } else list.appendChild(el('p', 'soft', 'Ses kanalında değilsin. Girmek için bir kanala dokun.'));
      var rest = d.channels.filter(function (c) { return !c.here; }), empty = rest.filter(function (c) { return !c.people.length; });
      rest.forEach(function (c) { if (c.people.length) cards.push([room(c), c.people.length]); });
      // Kartlar sırayla en kısa sütuna konur.
      var grid = el('div', 'vcols'), cols = [], n = Math.max(1, Math.min(wide, cards.length));
      for (var i = 0; i < n; i++) { var c = el('div', 'vcol'); c.style.width = 100 / n + '%'; grid.appendChild(c); cols.push({ e: c, n: 0 }); }
      cards.forEach(function (c) {
        var low = cols.reduce(function (m, x) { return x.n < m.n ? x : m; });
        low.e.appendChild(c[0]); low.n += c[1] + 2;
      });
      list.appendChild(grid);
      if (empty.length) { list.appendChild(el('div', 'part soft', 'Boş kanallar')); empty.forEach(function (c) { list.appendChild(room(c)); }); }
      if (!d.channels.length) list.appendChild(el('p', 'soft', "Kanalları görmek için Micup'ta bir sunucu aç."));
      list.scrollTop = at;
    }
    return {
      needs: 'sesli',
      fit: function (w, h) {
        high = h; tight = w < 440;
        wide = Math.max(1, Math.floor((w - 28) / (w > 700 ? 320 : 290)));
        box.className = 'widget w-sesli' + (w < 280 ? ' slim' : tight ? ' tight' : w > 700 ? ' wide' : '');
        paint();
      },
      update: function (d) { data = d; if (!busy) paint(); }
    };
  };

  // Cihazda yazılan veya yapıştırılan yazı bilgisayarın panosuna gider; içinde bağlantı varsa tarayıcıda açılır.
  // Dosya gönderme sayfa değişince de sürer; kutu yalnızca durumunu gösterir.
  var post = (function () {
    var queue = [], now = null, sent = 0, total = 0, said = '', wrong = [], seen = [];
    function tell() { seen.forEach(function (f) { f(); }); }
    function size(n) { return n < 1048576 ? Math.max(1, Math.round(n / 1024)) + ' KB' : (n / 1048576).toFixed(n < 10485760 ? 1 : 0).replace('.', ',') + ' MB'; }
    function next() {
      var f = now = queue.shift() || null;
      if (!f) {
        said = (sent ? sent + ' dosya bilgisayarda' : '') + (wrong.length ? (sent ? '. ' : '') + wrong[0] + (wrong.length > 1 ? ' (ve ' + (wrong.length - 1) + ' dosya daha gitmedi)' : '') : '');
        total = 0;
        if (said) P.note(said);
        return tell();
      }
      f.at = 0; f.lost = 0; f.step = 1048576;
      tell();
      P.call('POST', '/api/aktar', { name: f.file.name.slice(-200), size: f.file.size }, function (status, d) {
        if (now !== f) { if (d.id) P.call('POST', '/api/aktar', { cancel: d.id }, function () {}); return; }
        if (status !== 200) return end(f, status, d);
        if (d.done) { sent++; return next(); }
        f.id = d.id; piece(f);
      });
    }
    function end(f, status, d) {
      if (status === 401) { queue = []; P.showPair(); }
      wrong.push(f.file.name + ': ' + (d && d.error || 'bilgisayara ulaşılamıyor'));
      if (status === 0) queue = []; // bağlantı yoksa kalanlar da gitmez
      next();
    }
    function piece(f) {
      var cut = f.file.slice || f.file.webkitSlice;
      P.call('POST', '/api/aktar/parca?id=' + f.id + '&at=' + f.at, cut.call(f.file, f.at, Math.min(f.file.size, f.at + f.step)), function (status, d) {
        if (now !== f) return;
        if (status === 200) {
          f.lost = 0;
          if (d.done) { sent++; return next(); }
          f.at = d.at; tell();
          return piece(f);
        }
        // Bağlantı kısa süre koptuysa kaldığı yerden sürer; yavaş ağda parça küçülür.
        if (status !== 0 || ++f.lost > 20) return end(f, status, d);
        f.step = 262144; tell();
        setTimeout(function () { if (now === f) piece(f); }, 1500);
      });
    }
    return {
      add: function (files) {
        var i;
        if (!now) { sent = total = 0; wrong = []; said = ''; }
        for (i = 0; i < files.length; i++) queue.push({ file: files[i] });
        total += files.length;
        if (!now) next(); else tell();
      },
      stop: function () {
        var f = now;
        queue = []; now = null; total = 0;
        said = sent ? sent + ' dosya gitti, kalanı durduruldu' : 'Gönderme durduruldu';
        if (f && f.id) P.call('POST', '/api/aktar', { cancel: f.id }, function () {});
        tell();
      },
      state: function () {
        if (!now) return { busy: false, text: said, sent: sent };
        var n = total - queue.length;
        return { busy: true, part: now.file.size ? now.at / now.file.size : 1, text: now.lost ? 'Bağlantı koptu, yeniden deneniyor…' : (total > 1 ? n + ' / ' + total + ' · ' : '') + size(now.at) + ' / ' + size(now.file.size) + ' · ' + now.file.name };
      },
      watch: function (box, f) { seen = seen.filter(function (x) { return document.body.contains(x.box); }); f.box = box; seen.push(f); }
    };
  })();

  var draft = ''; // yarım kalan yazı sayfa değişince silinmesin
  MAKE.gonder = function (box) {
    var head = el('div', 'head'), came = el('button', 'clean', 'Gelenler'), text = el('textarea'), bar = el('div', 'acts'), copy = el('button', '', 'Panoya koy'), open = el('button', '', 'Bağlantıyı aç'), busy = false;
    var files = el('div', 'acts'), going = el('div', 'going'), line = el('p', 'soft'), track = el('div', 'track'), fill = el('i'), stop = el('button', '', 'Durdur'), after = el('div', 'after'), done = el('p', 'soft'), show = el('button', '', 'Klasörü aç');
    text.maxLength = 10000; text.placeholder = 'Yaz veya yapıştır…'; text.setAttribute('aria-label', 'Gönderilecek yazı'); text.spellcheck = false; text.value = draft;
    function half(parent, e) { var s = el('span', 'act'); s.style.width = '50%'; s.appendChild(e); parent.appendChild(s); return s; }
    half(bar, copy); half(bar, open);
    // Seçme kutusu düğmenin üstünde görünmeden durur: eski iPad'lerde de tek dokunuşla açılır.
    function picker(caption, icon, accept) {
      var b = el('div', 'pick'), i = el('input');
      b.innerHTML = draw(P.icons[icon]); b.appendChild(el('span', '', caption));
      i.type = 'file'; i.multiple = true; if (accept) i.accept = accept;
      i.setAttribute('aria-label', caption + ' gönder');
      i.addEventListener('change', function () { var l = [].slice.call(i.files || []); i.value = ''; if (l.length) post.add(l); }, false);
      own(i); b.appendChild(i);
      half(files, b);
    }
    picker('Fotoğraf', 'photo', 'image/*,video/*');
    picker('Dosya', 'folder', '');
    track.appendChild(fill);
    [stop, line, track].forEach(function (e) { going.appendChild(e); });
    [show, done].forEach(function (e) { after.appendChild(e); });
    line.setAttribute('role', 'status');
    came.addEventListener('click', function () { if (window.DeckInbox) window.DeckInbox.open(); }, false);
    head.appendChild(came); head.appendChild(el('span', '', 'Bilgisayara gönder'));
    [head, text, bar, files, going, after].forEach(function (e) { box.appendChild(e); });
    own(text);
    function link() { var m = text.value.match(/(^|\s)((https?:\/\/|www\.)[^\s"<>]+)/i); return m ? m[2].replace(/[.,;:!?)]+$/, '') : ''; }
    function paint() { draft = text.value; copy.disabled = busy || !/\S/.test(text.value); open.disabled = busy || !link(); }
    function progress() {
      var s = post.state();
      files.hidden = s.busy; going.hidden = !s.busy;
      after.hidden = s.busy || !s.text; show.hidden = !s.sent;
      put(s.busy ? line : done, s.text);
      if (s.busy) fill.style.width = Math.round(s.part * 100) + '%';
    }
    function send(body, said) {
      if (busy) return;
      var was = text.value;
      busy = true; paint();
      P.call('POST', '/api/gonder', body, function (status, d) {
        busy = false;
        if (status === 200) { if (text.value === was) text.value = ''; text.blur(); P.note(said); } else fail(status, d);
        paint();
      });
    }
    copy.addEventListener('click', function () { send({ text: text.value }, 'Bilgisayarın panosunda, Ctrl+V ile yapıştır'); }, false);
    open.addEventListener('click', function () { send({ text: link(), open: true }, 'Bilgisayarda açıldı'); }, false);
    stop.addEventListener('click', post.stop, false);
    show.addEventListener('click', function () { P.call('POST', '/api/aktar', { show: true }, function (status, d) { if (status === 200) P.note('Bilgisayarda açıldı'); else fail(status, d); }); }, false);
    text.addEventListener('input', paint, false);
    post.watch(box, progress);
    paint(); progress();
    // Kutu, klavye açıkken de düğmeler görünsün diye çok uzamaz. Alçak kutuda başlık ve sonuç satırı gizlenir.
    return { fit: function (w, h) { var low = h < 250; box.className = 'widget w-gonder' + (low ? ' low' : ''); text.style.height = clamp(h - (low ? 136 : 262), 40, 220) + 'px'; } };
  };

  // Parmak hareketleri tek sırada gider: yanıt beklenirken gelenler birleştirilir, yavaş ağda gecikme birikmez.
  MAKE.fare = function (box) {
    var SPEEDS = [['Yavaş', .7], ['Normal', 1.2], ['Hızlı', 2]], speed = 1, SLOP = 7, TAP = 300;
    var head = el('div', 'head', 'Dokunmatik fare'), pace = el('button', 'clean'), pad = el('div', 'pad'), hint = el('div', 'soft'), bar = el('div', 'acts');
    var queue = [], busy = false, held = [false, false], beat = null, rest = [0, 0, 0, 0], told = 0;
    var mode = '', most = 0, moved = false, began = 0, x = 0, y = 0, seen = 0, lastTap = 0, again = false, drag = false;
    try { speed = Number(localStorage.getItem('deckMouse') || 1); } catch (e) {}
    if (!SPEEDS[speed]) speed = 1;

    // Yazı uzunsa istek küçük parçalara bölünür.
    function flush() {
      if (busy || !queue.length) return;
      var n = 0, room = 400;
      while (n < queue.length && n < 40 && (n === 0 || room > 0)) { room -= queue[n][0] === 't' ? queue[n][1].length + 10 : 10; if (n && room < 0) break; n++; }
      busy = true;
      P.call('POST', '/api/fare', { e: queue.splice(0, n) }, function (status, d) {
        busy = false;
        if (status !== 200) {
          queue = []; field.value = typed = '';
          if (status === 401) return P.showPair();
          if (Date.now() - told > 4000) { told = Date.now(); P.note(d.error || 'Bilgisayara ulaşılamıyor.'); }
          return;
        }
        flush();
      });
    }
    function add(e) {
      if (e[0] === 'c' || e[0] === 'd') field.value = typed = ''; // imleç başka yere gitti, eski yazı düzeltilemez
      var last = queue[queue.length - 1];
      if (last && last[0] === e[0] && (e[0] === 'm' || e[0] === 'w')) { last[1] = clamp(last[1] + e[1], -5000, 5000); last[2] = clamp(last[2] + e[2], -5000, 5000); }
      else queue.push(e);
      flush();
    }
    // Küsurat saklanır: yavaş hareket kaybolmaz.
    function step(kind, dx, dy, i) {
      rest[i] += dx; rest[i + 1] += dy;
      var a = Math.round(rest[i]), b = Math.round(rest[i + 1]);
      if (!a && !b) return;
      rest[i] -= a; rest[i + 1] -= b;
      add([kind, a, b]);
    }
    // Bir tuş basılıyken bilgisayara haber verilir; haber kesilirse bilgisayar tuşu kendisi bırakır.
    function hold(i, on) {
      if (held[i] === on) return;
      held[i] = on;
      add([on ? 'd' : 'u', i]);
      if (!beat) beat = setInterval(function () {
        if (!document.body.contains(box) || document.hidden) letGo();
        if (!held[0] && !held[1]) { clearInterval(beat); beat = null; } else if (!busy) { queue.push(['m', 0, 0]); flush(); }
      }, 400);
    }
    function letGo() { mode = ''; drag = false; [sol, sag].forEach(function (b) { b.className = ''; }); hold(0, false); hold(1, false); }

    function middle(t) { var a = t[0], b = t[1] || a; return [(a.clientX + b.clientX) / 2, (a.clientY + b.clientY) / 2]; }
    function from(t) { var p = middle(t); x = p[0]; y = p[1]; seen = Date.now(); }
    function start(e) {
      e.preventDefault();
      var t = e.targetTouches, a = document.activeElement;
      if (a && a.blur && a !== document.body && a !== field) a.blur(); // yazarken klavye kapanmasın
      if (t.length === 1) { mode = 'one'; most = 1; moved = false; began = Date.now(); rest = [0, 0, 0, 0]; again = began - lastTap < TAP; }
      else { mode = t.length === 2 ? 'two' : ''; most = Math.max(most, t.length); }
      from(t);
      pad.className = 'pad on';
    }
    function move(e) {
      e.preventDefault();
      var t = e.targetTouches, now = Date.now();
      if (!mode || t.length !== (mode === 'one' ? 1 : 2)) return;
      var p = middle(t), dx = p[0] - x, dy = p[1] - y, far = Math.sqrt(dx * dx + dy * dy);
      if (!moved) {
        if (far < SLOP) return;
        moved = true; from(t);
        if (again && mode === 'one') { drag = true; hold(0, true); }
        return;
      }
      if (mode === 'one') {
        // Hızlı çekince daha uzağa gider, yavaşta ince ayar yapılır.
        var gain = SPEEDS[speed][1] * clamp(.7 + far / Math.max(8, now - seen) * .9, .7, 3);
        step('m', dx * gain, dy * gain, 0);
      } else step('w', -dx * 2.5, dy * 2.5, 2); // içerik parmağı izler
      x = p[0]; y = p[1]; seen = now;
    }
    function end(e) {
      e.preventDefault();
      if (e.targetTouches.length) { mode = ''; return; } // kalan parmak imleci sıçratmasın
      var quick = e.type === 'touchend' && !moved && Date.now() - began < TAP;
      pad.className = 'pad'; mode = ''; lastTap = 0;
      if (drag) { drag = false; if (!/on/.test(sol.className)) hold(0, false); }
      else if (quick && most === 1 && !held[0]) { add(['c', 0]); lastTap = Date.now(); }
      else if (quick && most === 2 && !held[1]) add(['c', 1]);
    }
    // Klavye alanı: kutudaki değişiklik bilgisayarda da yapılır. Otomatik düzeltme ve dikte de böylece doğru gider.
    var field = el('input'), typed = '', extra = el('div', 'extra'), typing = false, wide = 0, tall = 0;
    function press(name) {
      if (name === 'Backspace' && typed) {
        field.value = typed.replace(/[\ud800-\udbff][\udc00-\udfff]$|[\s\S]$/, '');
        return sync();
      }
      if (name !== 'Backspace') field.value = typed = '';
      add(['k', name, 1]);
    }
    function sync() {
      var v = field.value.replace(/[\u0000-\u001f\u007f-\u009f]/g, ' '), i = 0, gone, part;
      while (i < v.length && i < typed.length && v.charAt(i) === typed.charAt(i)) i++;
      if (i && /[\ud800-\udbff]/.test(v.charAt(i - 1))) i--; // iki parçalı emoji bölünmesin
      gone = typed.slice(i).replace(/[\ud800-\udbff][\udc00-\udfff]/g, '-').length;
      typed = v; v = v.slice(i);
      for (; gone > 0; gone -= 100) add(['k', 'Backspace', Math.min(gone, 100)]);
      while (v) {
        part = v.slice(0, 100);
        if (v.length > 100 && /[\ud800-\udbff]$/.test(part)) part = part.slice(0, -1);
        add(['t', part]); v = v.slice(part.length);
      }
    }
    field.type = 'text'; field.placeholder = 'Yaz, bilgisayarda çıksın'; field.setAttribute('aria-label', 'Bilgisayara yaz'); field.maxLength = 1000;
    [['autocomplete', 'off'], ['autocorrect', 'off'], ['autocapitalize', 'none'], ['spellcheck', 'false'], ['enterkeyhint', 'enter']].forEach(function (a) { field.setAttribute(a[0], a[1]); });
    field.addEventListener('input', sync, false);
    field.addEventListener('keydown', function (e) {
      if (e.isComposing || e.ctrlKey || e.altKey || e.metaKey) return;
      var name = { 9: 'Tab', 13: 'Enter', 27: 'Esc', 38: 'Up', 40: 'Down' }[e.keyCode] || (e.keyCode === 8 && !field.value ? 'Backspace' : '');
      if (name) { e.preventDefault(); e.stopPropagation(); press(name); }
    }, false);
    own(field);
    [['Esc', 'Esc'], ['Tab', 'Tab'], ['Left', '←'], ['Up', '↑'], ['Down', '↓'], ['Right', '→'], ['Backspace', '⌫'], ['Enter', '↵']].forEach(function (k) {
      var s = el('span', 'act'), b = el('button', '', k[1]), wait = null;
      function stop() { clearTimeout(wait); b.className = ''; }
      function go(ms) { press(k[0]); if (!/Esc|Tab|Enter/.test(k[0])) wait = setTimeout(function () { if (document.body.contains(b) && !document.hidden) go(70); else stop(); }, ms); }
      b.setAttribute('aria-label', { Left: 'Sol ok', Right: 'Sağ ok', Up: 'Yukarı ok', Down: 'Aşağı ok', Backspace: 'Sil' }[k[0]] || k[0]);
      b.addEventListener('touchstart', function (e) { e.preventDefault(); stop(); b.className = 'on'; go(450); }, false);
      b.addEventListener('touchend', function (e) { e.preventDefault(); stop(); }, false);
      b.addEventListener('touchcancel', stop, false);
      own(b); s.style.width = '12.5%'; s.appendChild(b); extra.appendChild(s);
    });
    function board(on) {
      typing = on; field.hidden = extra.hidden = !on;
      field.value = typed = '';
      keys.className = on ? 'lit' : ''; keys.setAttribute('aria-pressed', String(on));
      if (wide) arrange();
      if (on) field.focus(); else field.blur();
    }

    function key(i, name) {
      var s = el('span', 'act'), b = el('button', '', name);
      b.addEventListener('touchstart', function (e) { e.preventDefault(); b.className = 'on'; hold(i, true); }, false);
      ['touchend', 'touchcancel'].forEach(function (n) { b.addEventListener(n, function (e) { e.preventDefault(); if (e.targetTouches.length) return; b.className = ''; hold(i, false); }, false); });
      own(b); s.style.width = '40%'; s.appendChild(b); bar.appendChild(s);
      return b;
    }
    var sol = key(0, 'Sol tık'), middleKey = el('span', 'act'), keys = el('button');
    keys.innerHTML = draw(P.icons.keyboard); keys.setAttribute('aria-label', 'Klavye');
    keys.addEventListener('click', function () { board(!typing); }, false);
    middleKey.style.width = '20%'; middleKey.appendChild(keys); bar.appendChild(middleKey);
    var sag = key(1, 'Sağ tık');
    function paint() { put(pace, 'Hız: ' + SPEEDS[speed][0]); }
    pace.addEventListener('click', function () { speed = (speed + 1) % 3; try { localStorage.setItem('deckMouse', speed); } catch (e) {} paint(); }, false);
    head.insertBefore(pace, head.firstChild);
    ('ontouchstart' in window ? ['Dokun: tıkla', 'İki parmak dokun: sağ tık', 'İki parmak sürükle: kaydır', 'Çift dokun, bırakmadan sürükle: taşı'] : ['Bu alan telefon ve tabletin dokunmatik ekranında çalışır']).forEach(function (t) { hint.appendChild(el('div', '', t)); });
    pad.setAttribute('aria-label', 'Dokunmatik yüzey'); pad.setAttribute('role', 'application');
    pad.appendChild(hint);
    pad.addEventListener('touchstart', start, false);
    pad.addEventListener('touchmove', move, false);
    ['touchend', 'touchcancel'].forEach(function (n) { pad.addEventListener(n, end, false); });
    own(pad);
    [head, field, extra, pad, bar].forEach(function (e) { box.appendChild(e); });
    paint(); board(false);
    // Klavye ekranın altını kapattığı için yazı alanı üsttedir.
    function arrange() {
      var w = wide, h = tall, low = h < 230, high = h - (low ? 80 : 126) - (typing ? 110 : 0);
      box.className = 'widget w-fare' + (low ? ' low' : '');
      pad.hidden = typing && high < 40;
      pad.style.height = Math.max(40, high) + 'px';
      hint.hidden = high < 130 || w < 200;
      hint.style.paddingTop = Math.max(0, Math.round((high - 104) / 2)) + 'px';
    }
    return { fit: function (w, h) { wide = w; tall = h; arrange(); } };
  };

  // Yalnızca masaüstünde: telefonlar bu listeye ulaşamaz.
  MAKE.pano = function (box) {
    var head = el('div', 'head'), clean = el('button', 'clean', 'Temizle'), list = el('div', 'items'), shown = null;
    head.appendChild(clean); head.appendChild(el('span', '', 'Pano geçmişi'));
    box.appendChild(head); box.appendChild(list);
    function send(change, done) { P.call('POST', '/api/pano', change, function (status, d) { if (status === 200) { give('pano', d); if (done) done(); soon('pano', 300); } else fail(status, d); }); }
    clean.addEventListener('click', function () { send({ clear: true }); }, false);
    return {
      needs: 'pano',
      fit: function (w, h) { list.style.height = Math.max(0, h - 60) + 'px'; },
      update: function (d) {
        var key = JSON.stringify(d.items);
        if (key === shown) return;
        shown = key;
        clean.hidden = !d.items.length;
        list.innerHTML = '';
        if (!d.items.length) list.appendChild(el('p', 'soft', 'Kopyaladığın yazılar burada görünür. Bilgisayar kapanınca silinir.'));
        d.items.forEach(function (i) {
          var r = el('button', '', i.text.replace(/\s+/g, ' '));
          r.addEventListener('click', function () { send({ copy: i.id }, function () { P.note('Kopyalandı'); }); }, false);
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
        box.className = 'widget w-sayac' + (side ? ' side' : '') + (side && w < 230 ? ' slim' : '') + (side && w < 230 && h < 104 ? ' mini' : '') + (left(m) <= 0 ? ' over' : '');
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
  var SOURCES = { mixer: ['/api/mixer', 1500], pc: ['/api/pc', 2000], todo: ['/api/todo', 5000], not: ['/api/not', 4000], obs: ['/api/obs', 2000], sesli: ['/api/sesli', 2000], pano: ['/api/pano', 1500] };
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
  window.DeckWidgets = { make: make, use: use, kinds: KINDS, ask: ask, el: el, put: put, give: give, day: day,
    sky: function (code, light) { var s = sky(code, light); return [draw(SKY[s[0]]), s[1]]; },
    add: function (id, source, build) { MAKE[id] = build; SOURCES[id] = source; } };
})();
