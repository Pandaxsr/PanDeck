// Yalnızca masaüstünde duran widget'lar: geri sayım, son dosyalar ve hızlı başlat. widgets.js'ten sonra yüklenir.
(function () {
  'use strict';
  var P = window.DeckPanel, W = window.DeckWidgets, el = W.el, put = W.put;
  var DAY = 86400000, icons = {};

  function plus(head, label, run) {
    var b = el('button', 'more', '+');
    b.setAttribute('aria-label', label); b.title = label;
    b.addEventListener('click', run, false);
    head.insertBefore(b, head.firstChild);
    return b;
  }
  // Aynı simge bir kez sorulur.
  function icon(key, box) {
    function show() { if (icons[key]) { var i = el('img'); i.alt = ''; i.src = icons[key]; box.innerHTML = ''; box.appendChild(i); } }
    if (icons[key] !== undefined) return show();
    P.call('GET', '/api/simge?k=' + encodeURIComponent(key), null, function (status, d) { icons[key] = status === 200 ? d.image : undefined; show(); });
  }
  function sender(url, name) {
    return function (change, done) {
      P.call('POST', url, change, function (status, d) {
        if (status !== 200) return P.note(d.error || 'Olmadı, yeniden dene.');
        if (d.items) W.give(name, d);
        if (done) done(d);
      });
    };
  }

  // ---------- Geri sayım ----------
  W.add('gun', ['/api/gun', 30000], function (box) {
    var head = el('div', 'head'), big = el('div', 'first'), number = el('b'), name = el('span'), list = el('div', 'items'), form = el('form');
    var title = el('input'), date = el('input'), ok = el('button', 'main', 'Ekle'), no = el('button', '', 'Vazgeç');
    var send = sender('/api/gun', 'gun'), items = null, shown = '', height = 0, today = '';
    head.appendChild(el('span', '', 'Geri sayım'));
    var add = plus(head, 'Geri sayım ekle', function () { form.hidden = false; title.value = date.value = ''; title.focus(); });
    big.appendChild(number); big.appendChild(name);
    title.type = 'text'; title.maxLength = 60; title.placeholder = 'Ne için?'; title.setAttribute('aria-label', 'Adı');
    date.type = 'date'; date.max = '2199-12-31'; date.setAttribute('aria-label', 'Günü');
    ok.type = 'submit'; form.hidden = true;
    [title, date, ok, no].forEach(function (e) { form.appendChild(e); });
    [head, big, list, form].forEach(function (e) { box.appendChild(e); });
    function close() { form.hidden = true; }
    no.addEventListener('click', close, false);
    form.addEventListener('keydown', function (e) { if (e.key === 'Escape') close(); }, false);
    form.addEventListener('submit', function (e) { e.preventDefault(); send({ name: title.value, date: date.value }, close); }, false);
    function days(d) { var p = d.split('-'), n = new Date(); return Math.round((Date.UTC(p[0], p[1] - 1, p[2]) - Date.UTC(n.getFullYear(), n.getMonth(), n.getDate())) / DAY); }
    function words(n) { return n === 0 ? 'Bugün' : n === 1 ? 'Yarın' : n > 0 ? n + ' gün' : -n + ' gün geçti'; }
    function remove(i) {
      var x = el('button', 'x', '×');
      x.title = 'Sil'; x.setAttribute('aria-label', i.name + ' geri sayımını sil');
      x.addEventListener('click', function () { send({ remove: i.id }); }, false);
      return x;
    }
    function paint() {
      if (!items) return;
      // En yakın gün başta, geçenler sonda.
      var all = items.map(function (i) { return { id: i.id, name: i.name, left: days(i.date) }; }).sort(function (a, b) { return (a.left < 0) - (b.left < 0) || (a.left < 0 ? b.left - a.left : a.left - b.left); });
      var key = JSON.stringify(all) + (height < 130);
      if (key === shown) return;
      shown = key;
      var one = all[0], old = big.querySelector('.x');
      if (old) big.removeChild(old);
      put(number, one ? words(one.left) : ''); put(name, one ? one.name : 'Artıya basıp bir gün ekle: yayın, teslim, doğum günü…');
      if (one) big.appendChild(remove(one));
      list.innerHTML = '';
      all.slice(1).forEach(function (i) { var r = el('div', 'line'); r.appendChild(remove(i)); r.appendChild(el('b', '', words(i.left))); r.appendChild(el('span', '', i.name)); list.appendChild(r); });
      list.style.height = Math.max(0, height - 58 - big.offsetHeight) + 'px';
    }
    return {
      needs: 'gun',
      fit: function (w, h) { height = h; number.style.fontSize = Math.round(Math.max(22, Math.min(h * .26, w * .13, 56))) + 'px'; shown = ''; paint(); },
      update: function (d) { items = d.items; paint(); },
      tick: function (now) { var t = now.toDateString(); if (t !== today) { today = t; paint(); } } // gece yarısı
    };
  });

  // ---------- Son dosyalar ----------
  W.add('dosya', ['/api/dosya', 8000], function (box) {
    var list = el('div', 'items'), send = sender('/api/dosya', 'dosya'), shown = null;
    box.appendChild(el('div', 'head', 'Son dosyalar')); box.appendChild(list);
    return {
      needs: 'dosya',
      fit: function (w, h) { list.style.height = Math.max(0, h - 56) + 'px'; },
      update: function (d) {
        var key = JSON.stringify(d.items);
        if (key === shown) return;
        shown = key;
        list.innerHTML = '';
        if (!d.items.length) list.appendChild(el('p', 'soft', 'Açtığın dosyalar burada görünür. Görünmüyorsa Windows ayarlarında son açılan öğeler kapalıdır.'));
        d.items.forEach(function (i) {
          var r = el('button', 'file'), art = el('i');
          r.title = i.name;
          r.appendChild(art); r.appendChild(el('span', '', i.name)); r.appendChild(el('small', '', i.folder));
          icon(i.icon, art);
          r.addEventListener('click', function () { send({ open: i.id }); }, false);
          list.appendChild(r);
        });
      }
    };
  });

  // ---------- Hızlı başlat ----------
  W.add('baslat', ['/api/baslat', 3000], function (box) {
    var head = el('div', 'head'), title = el('span', '', 'Hızlı başlat'), list = el('div', 'items'), send = sender('/api/baslat', 'baslat');
    var items = [], shown = null, picking = false, names = [], search = el('input'), found = el('div');
    head.appendChild(title);
    var add = plus(head, 'Ekle veya çıkar', function () {
      if (picking) return close();
      picking = true; shown = null; search.value = ''; names = [];
      paint(); search.focus();
      send({ names: true }, function (d) { names = d.names; match(); });
    });
    box.appendChild(head); box.appendChild(list);
    search.type = 'text'; search.placeholder = 'Program ara'; search.setAttribute('aria-label', 'Program ara');
    search.addEventListener('input', match, false);
    search.addEventListener('keydown', function (e) { if (e.key === 'Escape') close(); }, false);
    function close() { picking = false; shown = null; paint(); }
    function match() {
      var q = search.value.toLocaleLowerCase('tr').trim();
      found.innerHTML = '';
      if (!q) return;
      var hits = names.filter(function (n) { return n.toLocaleLowerCase('tr').indexOf(q) >= 0; }).slice(0, 20);
      if (!hits.length) found.appendChild(el('p', 'soft', 'Bu adla program yok.'));
      hits.forEach(function (n) { var b = el('button', 'pick', n); b.addEventListener('click', function () { send({ add: n }, close); }, false); found.appendChild(b); });
    }
    function paint() {
      var key = JSON.stringify(items) + picking;
      if (key === shown) return;
      shown = key;
      put(title, picking ? 'Ekle veya çıkar' : 'Hızlı başlat'); put(add, picking ? '×' : '+');
      list.innerHTML = '';
      if (picking) {
        var folder = el('button', 'pick', 'Klasör seç…');
        folder.addEventListener('click', function () { send({ folder: true }, close); }, false);
        [search, found, folder].forEach(function (e) { list.appendChild(e); });
        items.forEach(function (i) {
          var r = el('div', 'line'), x = el('button', 'x', '×');
          x.title = 'Çıkar'; x.setAttribute('aria-label', i.name + ' kısayolunu çıkar');
          x.addEventListener('click', function () { send({ remove: i.id }); }, false);
          r.appendChild(x); r.appendChild(el('span', '', i.name)); list.appendChild(r);
        });
        return;
      }
      if (!items.length) return list.appendChild(el('p', 'soft', 'Artıya basıp program veya klasör ekle.'));
      items.forEach(function (i) {
        var b = el('button', 'tile'), art = el('i');
        b.title = i.name;
        b.appendChild(art); b.appendChild(el('span', '', i.name));
        icon(i.icon, art);
        b.addEventListener('click', function () { send({ open: i.id }, function () { P.note(i.name + ' açılıyor'); }); }, false);
        list.appendChild(b);
      });
    }
    return {
      needs: 'baslat',
      fit: function (w, h) { list.style.height = Math.max(0, h - 56) + 'px'; },
      update: function (d) { items = d.items; var focus = picking && document.activeElement === search; paint(); if (focus) search.focus(); }
    };
  });
})();
