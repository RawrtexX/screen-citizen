<script lang="ts">
  // Öffentliche Galerie: Layouts ansehen, Code kopieren oder Datei laden. Keine Anmeldung, kein Server.
  import { entries, matches, stats, type Entry } from './data';
  import { G, fill, type GLang } from './text';
  import { encodeLayout, layoutJson, download, copyText } from '../lib/share';
  import { findShip } from '../lib/ships';
  import { mfdById } from '../lib/mfd';

  const REPO = 'https://github.com/RawrtexX/screen-citizen';

  let lang = $state<GLang>(navigator.language.toLowerCase().startsWith('de') ? 'de' : 'en');
  const T = $derived(G[lang]);
  $effect(() => {
    document.documentElement.lang = lang;
  });

  const all = entries();
  let query = $state('');
  let kind = $state<'all' | 'official' | 'community'>('all');
  let copied = $state<string | null>(null);

  const shipName = (cls: string) => findShip(cls)?.name ?? cls.replace(/^[A-Z]{3,4}_/, '').replace(/_/g, ' ');

  const shown = $derived(
    all
      .filter((e) => !e.layout.lang || e.layout.lang === lang)
      .filter((e) => kind === 'all' || (kind === 'official') === e.official)
      .filter((e) => matches(e, query, shipName))
      .sort((a, b) => Number(b.official) - Number(a.official) || a.layout.name.localeCompare(b.layout.name)),
  );

  function accent(e: Entry): string {
    return mfdById(e.layout.theme?.mfd)?.accent ?? e.layout.theme?.accent ?? '#4aa8ff';
  }

  async function copy(e: Entry) {
    if (await copyText(await encodeLayout(e.layout))) {
      copied = e.id;
      setTimeout(() => (copied === e.id ? (copied = null) : null), 1800);
    }
  }
</script>

<div class="page">
  <header>
    <img src="./icon.svg" alt="" width="40" height="40" />
    <div class="ttl">
      <h1>Screen Citizen <span>{T.title}</span></h1>
      <p>{T.sub}</p>
    </div>
    <div class="langs">
      <button class:sel={lang === 'de'} onclick={() => (lang = 'de')}>DE</button>
      <button class:sel={lang === 'en'} onclick={() => (lang = 'en')}>EN</button>
    </div>
  </header>

  <p class="how">{T.how}</p>

  <div class="bar">
    <input type="search" bind:value={query} placeholder={T.search} aria-label={T.search} />
    <div class="kinds">
      <button class:sel={kind === 'all'} onclick={() => (kind = 'all')}>{T.all}</button>
      <button class:sel={kind === 'official'} onclick={() => (kind = 'official')}>{T.official}</button>
      <button class:sel={kind === 'community'} onclick={() => (kind = 'community')}>{T.community}</button>
    </div>
  </div>

  {#if shown.length}
    <div class="grid">
      {#each shown as e (e.id)}
        {@const s = stats(e.layout)}
        {@const first = e.layout.pages[0]}
        <article style:--acc={accent(e)}>
          <div class="stripe"></div>
          <div class="head">
            <h2>{e.layout.name}</h2>
            <span class="badge" class:comm={!e.official}>{e.official ? T.official : T.community}</span>
          </div>
          {#if e.author}<div class="by">{fill(T.by, { a: e.author })}</div>{/if}
          {#if e.layout.description}<p class="desc">{e.layout.description}</p>{/if}
          {#if e.layout.ships?.length || e.layout.onFoot}
            <div class="chips">
              {#if e.layout.onFoot}<span class="chip">{T.onFoot}</span>{/if}
              {#each e.layout.ships ?? [] as cls}<span class="chip">{shipName(cls)}</span>{/each}
            </div>
          {/if}

          {#if first}
            <div class="preview" aria-hidden="true">
              <div class="ptabs">{#each e.layout.pages.slice(0, 6) as p, i}<span class:cur={i === 0}>{p.title}</span>{/each}</div>
              {#each first.groups.slice(0, 3) as g}
                {#if g.power || g.widget}
                  <div class="block">{g.title || (g.power ? T.tools.power : T.tools[g.widget?.type ?? ''] ?? '')}</div>
                {:else}
                  <div class="pg" style:grid-template-columns="repeat({first.columns}, 1fr)">
                    {#each (g.buttons ?? []).slice(0, 12) as b}
                      <span style:grid-column="span {Math.min(b.span, first.columns)}" style:grid-row="span {b.rows}" style:--c={b.color ?? 'transparent'}>{b.label}</span>
                    {/each}
                  </div>
                {/if}
              {/each}
            </div>
          {/if}

          <div class="meta">
            <span>{s.pages === 1 ? T.page1 : fill(T.pages, { n: s.pages })}</span>
            <span>{fill(T.buttons, { n: s.buttons })}</span>
            {#if s.macros}<span>{s.macros === 1 ? T.macro1 : fill(T.macros, { n: s.macros })}</span>{/if}
            {#each s.tools as tool}<span class="tool">{T.tools[tool] ?? tool}</span>{/each}
          </div>

          <div class="actions">
            <button class="primary" onclick={() => copy(e)}>{copied === e.id ? T.copied : T.copy}</button>
            <button onclick={() => download(`${e.layout.id}.json`, layoutJson(e.layout))}>{T.file}</button>
          </div>
        </article>
      {/each}
    </div>
  {:else}
    <p class="none">{kind === 'community' && !query ? T.noneCommunity : T.none}</p>
  {/if}

  <section class="submit">
    <div>
      <h2>{T.submitTitle}</h2>
      <p>{T.submitText}</p>
    </div>
    <div class="links">
      <a class="btn primary" href="{REPO}/issues/new?template=layout.yml" target="_blank" rel="noopener">{T.submit}</a>
      <a class="btn" href="{REPO}/releases" target="_blank" rel="noopener">{T.download}</a>
    </div>
  </section>

  <footer>{T.foot}</footer>
</div>

<style>
  :global(html),
  :global(body) {
    -webkit-user-select: text;
    user-select: text;
    overscroll-behavior: auto;
  }
  .page {
    max-width: 1180px;
    margin: 0 auto;
    padding: 28px 20px 40px;
  }
  header {
    display: flex;
    align-items: center;
    gap: 14px;
  }
  header img {
    border-radius: 10px;
  }
  .ttl {
    flex: 1;
    min-width: 0;
  }
  h1 {
    margin: 0;
    font-size: 1.6rem;
    letter-spacing: -0.02em;
  }
  h1 span {
    color: var(--label-2);
    font-weight: 600;
  }
  .ttl p {
    margin: 2px 0 0;
    color: var(--label-2);
  }
  .langs,
  .kinds {
    display: flex;
    gap: 6px;
  }
  button,
  .btn {
    font: inherit;
    color: var(--text);
    background: var(--fill-2);
    border: 0;
    border-radius: 10px;
    padding: 8px 14px;
    cursor: pointer;
    text-decoration: none;
    font-weight: 550;
    display: inline-flex;
    align-items: center;
    touch-action: manipulation;
  }
  a.btn {
    position: relative;
  }
  a.btn::after {
    content: '';
    position: absolute;
    inset: min(0px, calc((100% - 44px) / 2)) 0;
  }
  button.sel {
    background: var(--tint-2);
    color: color-mix(in srgb, var(--accent) 55%, white);
  }
  .primary {
    background: var(--accent);
    color: var(--on-accent);
  }
  .how {
    margin: 18px 0 14px;
    padding: 12px 16px;
    border-radius: 12px;
    background: var(--tint);
    color: var(--text);
  }
  .bar {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    margin-bottom: 16px;
  }
  .bar input {
    flex: 1;
    min-width: 220px;
    font: inherit;
    color: var(--text);
    background: var(--fill);
    border: 0;
    border-radius: 10px;
    padding: 10px 14px;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(330px, 1fr));
    gap: 14px;
  }
  article {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 18px 18px 16px;
    border-radius: 18px;
    background: var(--card);
    box-shadow: inset 0 0.5px 0 var(--separator), var(--shadow);
    overflow: hidden;
  }
  .stripe {
    position: absolute;
    inset: 0 0 auto;
    height: 3px;
    background: var(--acc);
  }
  .head {
    display: flex;
    align-items: flex-start;
    gap: 8px;
  }
  h2 {
    flex: 1;
    margin: 0;
    font-size: 1.1rem;
    letter-spacing: -0.01em;
  }
  .badge {
    font-size: 0.75rem;
    font-weight: 650;
    padding: 3px 8px;
    border-radius: 999px;
    background: var(--fill-2);
    color: var(--label-2);
  }
  .badge.comm {
    background: color-mix(in srgb, var(--acc) 22%, transparent);
    color: var(--acc);
  }
  .by {
    margin-top: -4px;
    font-size: 0.85rem;
    color: var(--label-2);
  }
  .desc {
    margin: 0;
    color: var(--label-2);
    font-size: 0.92rem;
  }
  .chips,
  .meta {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }
  .chip {
    font-size: 0.78rem;
    padding: 3px 9px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--acc) 16%, transparent);
    color: var(--acc);
  }
  .meta span {
    font-size: 0.78rem;
    color: var(--label-2);
  }
  .meta span + span::before {
    content: '·';
    margin-right: 5px;
  }
  .preview {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 10px;
    border-radius: 12px;
    background: #000a;
    pointer-events: none;
  }
  .ptabs {
    display: flex;
    gap: 4px;
    overflow: hidden;
  }
  .ptabs span {
    font-size: 0.75rem;
    padding: 2px 7px;
    border-radius: 999px;
    color: var(--label-2);
    white-space: nowrap;
  }
  .ptabs .cur {
    background: var(--fill-2);
    color: var(--text);
  }
  .pg {
    display: grid;
    gap: 3px;
    grid-auto-rows: 26px;
  }
  .pg span {
    display: grid;
    place-items: center;
    overflow: hidden;
    padding: 0 3px;
    border-radius: 5px;
    font-size: 0.75rem;
    text-align: center;
    line-height: 1.1;
    background: var(--fill);
    box-shadow: inset 0 2px 0 -1px var(--c);
    color: var(--label-2);
  }
  .block {
    display: grid;
    place-items: center;
    height: 44px;
    border-radius: 6px;
    background: var(--fill);
    font-size: 0.7rem;
    color: var(--label-2);
  }
  .actions {
    display: flex;
    gap: 8px;
    margin-top: auto;
    padding-top: 4px;
  }
  .actions .primary {
    flex: 1;
  }
  .none {
    color: var(--label-2);
    text-align: center;
    padding: 40px 0;
  }
  .submit {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    margin-top: 28px;
    padding: 20px;
    border-radius: 18px;
    background: var(--card);
  }
  .submit p {
    margin: 4px 0 0;
    color: var(--label-2);
    max-width: 640px;
  }
  .links {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  footer {
    margin-top: 28px;
    font-size: 0.78rem;
    color: var(--label-3);
    text-align: center;
  }
</style>
