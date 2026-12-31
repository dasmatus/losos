/* The Markdown repos-html.browser.ts reads: a README with the HTML and CSS
 * a writer may use, and with what is kept out. */

export function fixtureReadme(): string {
  return `<h1><img src="art/salmon.png" alt="" width="56" height="56" align="center"> Garden</h1>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="art/dark.png">
  <img src="art/light.png" alt="The beds" width="300">
</picture>

<p align="center"><b id="bold">Beds</b> and <i>paths</i></p>

<div id="card" style="color: rgb(200, 0, 0); padding: 8px; border: 2px solid green; position: fixed; top: 0; z-index: 99; transform: scale(9); background-image: url(/api/state)">

Water **daily**.

</div>

<center>In the middle</center>

<table><tr><td bgcolor="#00ff00" id="cell">Green</td></tr></table>

<dl><dt>Bed</dt><dd>Where plants grow</dd></dl>

See [the plan](docs/plan.md#may), [the pictures](art/), [the box](/cloud/files) and [out](../../etc/passwd).

Written \`<b style="color: red">\` as code.

<style>[data-markdown] { display: none }</style>

<form action="/api/reset"><button id="press">Press</button><input name="q"></form>

<b onclick="window.__owned = 1" id="hot">Hot</b> <img src="art/missing.png" alt="Gone" onerror="window.__owned = 1">

<iframe src="/api/state"></iframe>

<div id="wide" style="width: 4000px">Wide</div>
`;
}

export function fixturePlan(): string {
  return '# Plan\n\n![North](../art/light.png) ![Top](/art/dark.png) and [home](../README.md).\n';
}
