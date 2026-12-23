import React, {type ReactNode} from 'react';
import Translate from '@docusaurus/Translate';

export type Hour = {from: number; to: number; clock: string; title: ReactNode; rented: ReactNode; owned: ReactNode};

/** The four moments of the day, and what each office makes of them. */
export const hours: Hour[] = [
  {
    from: 0.17,
    to: 0.29,
    clock: '09:00',
    title: <Translate id="losos.companies.day.work.title">Everyone sits down to work</Translate>,
    rented: (
      <Translate id="losos.companies.day.work.rented">
        Two people open files that sit with their provider.
      </Translate>
    ),
    owned: (
      <Translate id="losos.companies.day.work.owned">
        Two people open files that sit in their own cellar.
      </Translate>
    ),
  },
  {
    from: 0.34,
    to: 0.46,
    clock: '10:20',
    title: <Translate id="losos.companies.day.cut.title">The internet goes down</Translate>,
    rented: (
      <Translate id="losos.companies.day.cut.rented">
        Whatever isn't already on a laptop is out of reach.
      </Translate>
    ),
    owned: (
      <Translate id="losos.companies.day.cut.owned">
        Files, apps and the admin pages keep working over the office network.
      </Translate>
    ),
  },
  {
    from: 0.51,
    to: 0.64,
    clock: '13:00',
    title: <Translate id="losos.companies.day.order.title">A US order asks for their files</Translate>,
    rented: (
      <Translate id="losos.companies.day.order.rented">
        The provider holds the files, so the provider can be told to hand
        them over.
      </Translate>
    ),
    owned: (
      <Translate id="losos.companies.day.order.owned">
        No provider has a copy. Whoever wants the files has to come to you.
      </Translate>
    ),
  },
  {
    from: 0.69,
    to: 0.81,
    clock: '15:30',
    title: <Translate id="losos.companies.day.hire.title">A new colleague starts</Translate>,
    rented: <Translate id="losos.companies.day.hire.rented">One more seat on the subscription.</Translate>,
    owned: <Translate id="losos.companies.day.hire.owned">One more user account, and no fee for it.</Translate>,
  },
];
