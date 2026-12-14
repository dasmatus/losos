/* The Cloud entries and the sample documents tests/paper.browser.ts opens. */

export interface Entry {
  id: number;
  path: string;
  name: string;
  dir: boolean;
  size: number;
  mtime: number;
  etag: string;
  mime: string;
  favorite: boolean;
}

export const mimeOf = (name: string): string =>
  name.endsWith('.slidesx')
    ? 'application/vnd.losos.slides+tar+xz'
    : name.endsWith('.tmpltx')
      ? 'application/vnd.losos.tmplt+tar+xz'
      : name.endsWith('.paperx')
        ? 'application/vnd.losos.paper+tar+xz'
        : name.endsWith('.slides')
          ? 'text/vnd.losos.slides'
          : name.endsWith('.tmplt')
            ? 'text/vnd.losos.tmplt'
            : 'text/vnd.losos.paper';

export const entry = (id: number, path: string, mime = 'text/vnd.losos.paper'): Entry => ({
  id,
  path,
  name: path.split('/').pop()!,
  dir: false,
  size: 1,
  mtime: 1,
  etag: 'x',
  mime,
  favorite: false,
});

export interface Made {
  path: string;
  ifNew: string | null;
  pack: string | null;
  body: string | null;
  entry: Entry;
}

export const SAMPLE = `# Trip plan

Leave **early** and take *water*.

- Tent
- Stove

| Day | Where |
| --- | --- |
| 1 | Lake |

<Callout type="warning" title="Weather">
Check the forecast.
</Callout>

Kept as it was.[^1]

[^1]: The note.
`;

export const DECK = `<Slide layout="title">
# Trip plan

Matus
</Slide>

<Slide layout="content">
## Gear

- Tent
- Stove

<Notes>
Mention the stove.
</Notes>
</Slide>

<Slide layout="content">
## Route
</Slide>
`;
