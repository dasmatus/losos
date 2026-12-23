import React, {type ReactNode} from 'react';
import Translate from '@docusaurus/Translate';

/** One caption of the river, and the stretch of the story it shows for. */
export type Caption = {from: number; to: number; title: ReactNode; body: ReactNode};

/** What the salmon passes after the opening words. Each is a claim the
 * handbook makes in more words; change it here when it changes there. */
export const captions: Caption[] = [
  {
    from: 0.16,
    to: 0.28,
    title: <Translate id="losos.home.river.install.title">One stick, one question</Translate>,
    body: (
      <Translate id="losos.home.river.install.body">
        Boot the machine from a USB stick. The installer asks one question,
        wipes the disks and is done in about half an hour.
      </Translate>
    ),
  },
  {
    from: 0.34,
    to: 0.47,
    title: <Translate id="losos.home.river.password.title">Nothing follows it in</Translate>,
    body: (
      <Translate id="losos.home.river.password.body">
        The box has no login prompt and no SSH. You use it from a web
        browser, with one password you set yourself.
      </Translate>
    ),
  },
  {
    from: 0.53,
    to: 0.66,
    title: <Translate id="losos.home.river.night.title">Every night, one big leap</Translate>,
    body: (
      <Translate id="losos.home.river.night.body">
        At 00:07 it restarts and builds its system again from scratch. At
        03:00 it installs its own update.
      </Translate>
    ),
  },
  {
    from: 0.72,
    to: 0.83,
    title: <Translate id="losos.home.river.lan.title">The water is quiet up here</Translate>,
    body: (
      <Translate id="losos.home.river.lan.body">
        When the internet is down, your files, your apps and the admin pages
        keep working over your own network.
      </Translate>
    ),
  },
  {
    from: 0.89,
    to: 2,
    title: <Translate id="losos.home.river.disk.title">Home</Translate>,
    body: (
      <Translate id="losos.home.river.disk.body">
        Your files live on an encrypted disk in your own house. With a TPM
        chip in the machine, the key stays in the chip.
      </Translate>
    ),
  },
];
