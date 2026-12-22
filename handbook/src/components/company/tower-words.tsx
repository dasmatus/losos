import React, {type ReactNode} from 'react';
import Translate from '@docusaurus/Translate';

/** What each floor is for, and the stretch of the ride it shows for. Each
 * is a claim the handbook makes in more words. */
export const floors: {from: number; to: number; title: ReactNode; body: ReactNode}[] = [
  {
    from: 0.17,
    to: 0.27,
    title: <Translate id="losos.companies.tower.files.title">Files and photos</Translate>,
    body: (
      <Translate id="losos.companies.tower.files.body">
        Every colleague gets an account. They open LosOS Cloud in a browser
        or in the LosOS app.
      </Translate>
    ),
  },
  {
    from: 0.35,
    to: 0.45,
    title: <Translate id="losos.companies.tower.code.title">Code</Translate>,
    body: (
      <Translate id="losos.companies.tower.code.body">
        Repositories, issues and pull requests live in LosOS Repos. Your
        source code stops living on someone else's servers.
      </Translate>
    ),
  },
  {
    from: 0.53,
    to: 0.63,
    title: <Translate id="losos.companies.tower.calls.title">Meetings</Translate>,
    body: (
      <Translate id="losos.companies.tower.calls.body">
        Chat and calls run on the box too. A call is encrypted in each
        browser, so not even the box can listen in.
      </Translate>
    ),
  },
  {
    from: 0.7,
    to: 0.79,
    title: <Translate id="losos.companies.tower.paper.title">Paperwork</Translate>,
    body: (
      <Translate id="losos.companies.tower.paper.body">
        Find a contract by a sentence in it. The box indexes your Word,
        Excel, PowerPoint and PDF files, and the index never leaves it.
      </Translate>
    ),
  },
  {
    from: 0.87,
    to: 2,
    title: <Translate id="losos.companies.tower.box.title">All of it ends here</Translate>,
    body: (
      <Translate id="losos.companies.tower.box.body">
        One mini-PC in the cellar. No US cloud provider holds a copy, so no
        order served on one can hand it over.
      </Translate>
    ),
  },
];
