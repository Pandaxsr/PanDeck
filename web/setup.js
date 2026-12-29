// Kurulum: uygulama seçilir, eksikler kurulur, elle yapılacaklar adım adım anlatılır. app.js gibi ES5 ile yazıldı.
(function () {
  'use strict';
  var P = window.DeckPanel, E = window.DeckEdit, el = E.el, sheet = document.getElementById('sheet');
  var data = null, busy = false;

  function fail(status, d) {
    if (status === 401) return P.showPair();
    P.note(d.error || 'Bilgisayara ulaşılamıyor.');
  }

  function load(then) {
    P.note('Uygulamalara bakılıyor…', true);
    P.call('GET', '/api/setup', null, function (status, d) {
      if (status !== 200) return fail(status, d);
      P.note('');
      data = d;
      then();
    });
  }

  function todo(app) { return app.items.filter(function (i) { return i.on; }).length; }

  function list() {
    var box = E.begin('Kurulum'), f = E.field('Bilgisayarında kurulu uygulamalar');
    box.insertBefore(el('p', 'hint first', 'Bir uygulama seç: sayfası ve tuşları panele eklenir, yapılabilen ayarları kurulur. Kalanı adım adım anlatılır.'), f);
    data.apps.slice().sort(function (a, b) { return (todo(b) > 0) - (todo(a) > 0); }).forEach(function (app) {
      var n = todo(app), b = el('button', 'app');
      b.appendChild(el('span', 'state' + (n ? '' : ' ok'), n ? (app.page ? n + ' eksik' : 'Eklenmedi') : 'Hazır'));
      b.appendChild(el('b', '', app.name));
      b.addEventListener('click', function () { detail(app); }, false);
      f.appendChild(b);
    });
    if (!data.apps.length) f.appendChild(el('p', 'hint', 'Hazır kurulumu olan bir uygulama bulunamadı.'));
    E.reveal();
  }

  function steps(app, list, title) {
    if (!list.length) return;
    var f = E.field(title);
    list.forEach(function (s, i) {
      var row = el('div', 'guide');
      row.appendChild(el('span', 'no', String(i + 1)));
      var body = el('div', 'text');
      body.appendChild(el('p', '', s.text));
      (s.keys || []).forEach(function (k) {
        var b = el('button', 'chip', k);
        b.addEventListener('click', function () {
          P.call('POST', '/api/setup-key', { id: app.id, name: k }, function (status, d) {
            if (status !== 200) return fail(status, d);
            P.note('"' + k + '" kısayolu gönderildi.');
          });
        }, false);
        body.appendChild(b);
      });
      row.appendChild(body);
      f.appendChild(row);
    });
  }

  function detail(app) {
    var picks = {}, groups = {}, order = [], box = E.begin(app.name, app.items.length ? 'Kur' : ''), back = el('button', 'back', '‹ Bütün uygulamalar');
    back.addEventListener('click', list, false);
    box.appendChild(back);
    app.items.forEach(function (i) {
      picks[i.id] = i.on;
      if (!groups[i.group]) { groups[i.group] = []; order.push(i.group); }
      groups[i.group].push(i);
    });
    order.forEach(function (g) {
      var f = E.field(g);
      groups[g].forEach(function (i) {
        var c = el('button', '');
        function mark() { c.className = 'chip tick' + (picks[i.id] ? ' on' : ''); c.textContent = (picks[i.id] ? '✓ ' : '') + i.label; c.setAttribute('aria-pressed', String(picks[i.id])); }
        c.addEventListener('click', function () { picks[i.id] = !picks[i.id]; mark(); }, false);
        mark();
        f.appendChild(c);
      });
    });
    if (app.items.length) box.appendChild(el('p', 'hint pad', 'İşaretliler kurulur. Olan tuşlarına ve sahnelerine dokunulmaz.'));
    else box.appendChild(el('p', 'hint pad', 'Panel tarafında eksik yok.'));
    steps(app, app.steps, 'Kılavuz');
    sheet.onsubmit = function (e) {
      e.preventDefault();
      var chosen = app.items.filter(function (i) { return picks[i.id]; }).map(function (i) { return i.id; });
      if (!chosen.length) return P.note('Kurulacak bir şey seç.');
      if (busy) return;
      busy = true;
      P.note(app.name + ' kuruluyor…', true);
      P.call('POST', '/api/setup', { id: app.id, version: data.version, items: chosen }, function (status, d) {
        busy = false;
        if (status === 409) { P.note(d.error); return load(list); }
        if (status !== 200) return fail(status, d);
        P.note('');
        E.reload(function () { finish(app.id, d); });
      });
    };
    E.reveal();
  }

  function finish(id, result) {
    P.call('GET', '/api/setup', null, function (status, d) {
      if (status !== 200) return fail(status, d);
      data = d;
      var app = null, box = E.begin('Kurulum bitti');
      data.apps.forEach(function (a) { if (a.id === id) app = a; });
      if (result.done.length) {
        var f = E.field('Yapılanlar');
        result.done.forEach(function (t) { f.appendChild(el('p', 'done', '✓ ' + t)); });
      }
      if (result.left.length) steps(app, result.left.map(function (t) { return { text: t }; }), 'Sırada senin yapacakların');
      if (app) steps(app, app.steps, 'Kılavuz');
      var more = el('button', 'back', '‹ Bütün uygulamalar');
      more.addEventListener('click', list, false);
      box.appendChild(more);
      E.reveal();
    });
  }

  E.setup = function () { load(list); };
})();
