import postcss, {type Container, type Rule} from 'postcss';

/** The rules of a built stylesheet that depend on `flag`, something only a
 * script sets, once more with `instead` in its place. Read from the built
 * stylesheet, so nobody keeps two copies and only a browser without scripts
 * downloads them. */
export function twins(css: string, flag: RegExp, instead: string): string {
  const root = postcss.parse(css);
  root.walkRules((rule: Rule) => {
    const flagged = rule.selectors.filter((selector) => selector.search(flag) >= 0);
    if (flagged.length) rule.selectors = flagged.map((selector) => selector.replaceAll(new RegExp(flag, 'g'), instead));
    else rule.remove();
  });
  // Out of their layers, the copies win over what they are copies of.
  root.walkAtRules('layer', (layer) => {
    layer.replaceWith(layer.nodes ?? []);
  });
  const prune = (inside: Container): void => {
    inside.each((node) => {
      if (node.type === 'comment' || node.type === 'decl') return;
      if (node.type === 'atrule' && !['media', 'container', 'supports'].includes(node.name)) node.remove();
      else if ('nodes' in node && node.type === 'atrule') prune(node as Container);
      if ('nodes' in node && !node.nodes?.length) node.remove();
    });
  };
  prune(root);
  return root.toString();
}

const plain = 'html:not([data-hb-js])';
const chosen = (theme: string): string => `${plain}:has(#hb-theme-${theme}:checked)`;

/** The landers' own rules for a page that moves, but for those a script
 * switches on: the first caption is written with data-on and would never
 * hide again. drive.css shows the captions. */
export const moved = (css: string): string => twins(css, /html\[data-hb-js\](?!.*\[data-(?:landed|on)\])/, plain);

/** The colours and the rail, by the sidebar's own radio buttons and
 * checkbox (src/shell/plain.tsx). The rest of a page's dark colours hang on
 * an attribute only Docusaurus's script sets. */
export function frame(css: string): string {
  const dark = /(?:html|:root)?\[data-theme=["']?dark["']?\]/;
  return [
    twins(css, dark, chosen('dark')),
    `@media (prefers-color-scheme:dark){${twins(css, dark, `${plain}:not(:has(#hb-theme-light:checked))`)}`,
    `${twins(css, /\[data-theme-light\]/, chosen('light'))}}`,
    twins(css, /\[data-collapsible=["']?icon["']?\]/, ':has(#hb-rail:checked)'),
  ].join('\n');
}
