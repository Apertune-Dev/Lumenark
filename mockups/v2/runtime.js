// Small renderer for the mock-up screens. No build step and no dependencies.
// A screen is an HTML template plus a class whose renderVals() supplies its data.
//   {{path}}                       value lookup, no expressions
//   <sc-for list="{{x}}" as="y">   repeat
//   <sc-if value="{{x}}">          show when truthy
//   <screen-embed name="Develop">  another screen, attributes become props
(function () {
  const screens = {};
  const EVENTS = { onclick: 'click', oninput: 'input', onchange: 'change', ondoubleclick: 'dblclick' };
  const HOLE = /\{\{\s*([\w.$]+)\s*\}\}/g;
  const WHOLE = /^\{\{\s*([\w.$]+)\s*\}\}$/;

  const lookup = (path, scope) => path === 'true' ? true : path === 'false' ? false
    : path.split('.').reduce((v, k) => (v == null ? undefined : v[k]), scope);
  const resolve = (text, scope) => {
    const whole = text.match(WHOLE);
    return whole ? lookup(whole[1], scope) : text.replace(HOLE, (_, p) => lookup(p, scope) ?? '');
  };

  class Screen {
    constructor(props) { this.props = props; this.state = {}; }
    setState(change) {
      Object.assign(this.state = { ...this.state }, typeof change === 'function' ? change(this.state) : change);
      this.update();
    }
    update() {
      const next = document.createElement('div');
      next.append(...buildAll(this.template.content.childNodes, this.renderVals()));
      patchChildren(this.host, next);
    }
  }

  const buildAll = (nodes, scope) => [...nodes].flatMap((n) => build(n, scope));

  function build(node, scope) {
    if (node.nodeType === Node.TEXT_NODE) return [document.createTextNode(String(resolve(node.data, scope) ?? ''))];
    if (node.nodeType !== Node.ELEMENT_NODE) return [];
    const tag = node.localName;
    if (tag === 'sc-if') return resolve(node.getAttribute('value'), scope) ? buildAll(node.childNodes, scope) : [];
    if (tag === 'sc-for') {
      const as = node.getAttribute('as');
      return (resolve(node.getAttribute('list'), scope) || [])
        .flatMap((item, i) => buildAll(node.childNodes, { ...scope, [as]: item, $index: i }));
    }
    if (tag === 'screen-embed') {
      const el = document.createElement('div');
      el._embed = {};
      for (const a of node.attributes) el._embed[a.name] = resolve(a.value, scope);
      return [el];
    }
    const el = node.cloneNode(false);
    el._on = {};
    let value;
    for (const a of [...node.attributes]) {
      const v = resolve(a.value, scope);
      if (EVENTS[a.name]) { el.removeAttribute(a.name); el._on[EVENTS[a.name]] = v; }
      else if (a.name === 'defaultvalue') { el.removeAttribute(a.name); el.setAttribute('value', v); }
      else if (a.name === 'defaultchecked') { el.removeAttribute(a.name); if (v) el.setAttribute('checked', ''); }
      else if (a.name === 'value' && a.value.includes('{{')) { el.removeAttribute('value'); value = v; }
      else if (a.name === 'href' && v.endsWith('.html')) el.setAttribute('href', v + location.search);
      else if (v == null) el.removeAttribute(a.name);
      else el.setAttribute(a.name, String(v));
    }
    el.append(...buildAll(node.childNodes, scope));
    if (value !== undefined) { el._value = String(value); el.value = el._value; }
    return [el];
  }

  // Bring a freshly created subtree to life: listeners and embedded screens.
  function activate(el) {
    if (el.nodeType !== Node.ELEMENT_NODE) return;
    if (el._embed) return embed(el);
    for (const type in el._on) el.addEventListener(type, (e) => el._on[type]?.(e));
    el.childNodes.forEach(activate);
  }
  function embed(el) {
    const { name, ...props } = el._embed;
    el._screen = mount(name, props, el);
  }

  // Update in place so a slider being dragged keeps its element.
  function patchChildren(old, next) {
    const a = [...old.childNodes], b = [...next.childNodes];
    b.forEach((n, i) => {
      const o = a[i];
      if (!o) { old.append(n); activate(n); }
      else if (o.nodeType !== n.nodeType || o.nodeName !== n.nodeName || !o._embed !== !n._embed) { o.replaceWith(n); activate(n); }
      else if (o.nodeType === Node.TEXT_NODE) { if (o.data !== n.data) o.data = n.data; }
      else patch(o, n);
    });
    a.slice(b.length).forEach((o) => o.remove());
  }
  function patch(o, n) {
    if (o._embed) {
      o._embed = n._embed;
      const { name, ...props } = n._embed;
      o._screen.props = props;
      return o._screen.update();
    }
    for (const a of [...o.attributes]) if (!n.hasAttribute(a.name)) o.removeAttribute(a.name);
    for (const a of n.attributes) if (o.getAttribute(a.name) !== a.value) o.setAttribute(a.name, a.value);
    for (const type in n._on) if (!(type in o._on)) o.addEventListener(type, (e) => o._on[type]?.(e));
    o._on = n._on;
    patchChildren(o, n);
    if (n._value !== undefined) { o._value = n._value; if (o.value !== n._value) o.value = n._value; }
  }

  function mount(name, props, host) {
    const { template, create } = screens[name];
    const Logic = create(Screen);
    const screen = new Logic(props);
    screen.template = document.createElement('template');
    screen.template.innerHTML = template;
    screen.host = host;
    screen.update();
    return screen;
  }

  window.Mockups = {
    register: (name, screen) => { screens[name] = screen; },
    // Page options come from the address, e.g. develop.html?theme=nordic&density=comfortable
    start: (name) => mount(name, Object.fromEntries(new URLSearchParams(location.search)), document.getElementById('screen')),
  };
})();
