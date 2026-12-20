// Small helpers for every page of the website: a copy button on each code
// block and a search box. The pages read fine without this file.
const root = new URL('../', import.meta.url);

for (const block of document.querySelectorAll('pre')) {
  const button = Object.assign(document.createElement('button'), {className: 'copy', type: 'button', textContent: 'Copy'});
  button.addEventListener('click', async () => {
    try {
      await navigator.clipboard.writeText(block.querySelector('code')?.textContent ?? '');
      button.textContent = 'Copied';
    } catch {
      button.textContent = 'Select and copy by hand';
    }
    setTimeout(() => { button.textContent = 'Copy'; }, 1600);
  });
  block.append(button);
}

const holder = document.querySelector('.search');
if (holder) {
  holder.hidden = false;
  const input = holder.querySelector('input');
  const list = Object.assign(document.createElement('ul'), {hidden: true});
  list.setAttribute('aria-label', 'Search results');
  holder.append(list);
  let index;
  const load = async () => index ??= await (await fetch(new URL('search.json', root))).json();
  function show(items, words) {
    list.replaceChildren(...items.slice(0, 12).map(item => {
      const link = Object.assign(document.createElement('a'), {href: new URL(item.url, root).href});
      link.append(item.heading || item.title, Object.assign(document.createElement('small'), {textContent: item.title}));
      const row = document.createElement('li');
      row.append(link);
      return row;
    }));
    if (!items.length) list.append(Object.assign(document.createElement('li'), {className: 'none', textContent: `Nothing found for "${words}".`}));
    list.hidden = false;
  }
  input.addEventListener('input', async () => {
    const words = input.value.trim().toLowerCase();
    if (words.length < 2) { list.hidden = true; return; }
    const parts = words.split(/\s+/);
    const scored = [];
    for (const item of await load()) {
      const head = (item.heading + ' ' + item.title).toLowerCase(), text = item.text.toLowerCase();
      let score = 0;
      for (const part of parts) {
        if (head.includes(part)) score += 3;
        else if (text.includes(part)) score += 1;
        else { score = 0; break; }
      }
      if (score) scored.push([score, item]);
    }
    show(scored.sort((a, b) => b[0] - a[0]).map(pair => pair[1]), words);
  });
  input.addEventListener('keydown', event => {
    if (event.key === 'Escape') { list.hidden = true; input.blur(); }
    if (event.key === 'ArrowDown') { event.preventDefault(); list.querySelector('a')?.focus(); }
  });
  document.addEventListener('click', event => { if (!holder.contains(event.target)) list.hidden = true; });
  // Press "/" to jump to the search box, as on many documentation sites.
  document.addEventListener('keydown', event => {
    if (event.key === '/' && !/^(INPUT|TEXTAREA|SELECT)$/.test(document.activeElement?.tagName ?? '') && !document.activeElement?.isContentEditable) {
      event.preventDefault();
      input.focus();
    }
  });
}
