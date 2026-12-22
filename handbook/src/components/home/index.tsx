import React, {type ReactNode} from 'react';
import clsx from 'clsx';
import Link from '@docusaurus/Link';
import Translate from '@docusaurus/Translate';
import {Hint} from '@/components/hint';
import {buttonVariants} from '@/components/ui/button';
import styles from './home.module.css';

/* The parts the public site's own pages share: the landing page
 * (src/pages/index.tsx) and LosOS for companies (src/pages/companies.tsx).
 * Both draw their buttons, the "Coming soon" cards and the requirements
 * from here, so the two pages cannot drift apart. */

export {styles};

export const SOURCE = 'https://github.com/dasmatus/losos';

/** Every release, newest first. Not /releases/latest: GitHub serves that
 * only for a release that is not marked pre-release. */
export const RELEASES = 'https://github.com/dasmatus/losos/releases';

export type Action = {label: ReactNode; to?: string; href?: string};

/** `hint` is the small print about the primary action, shown in a tooltip
 * on it as the web UI does, never as grey text under the buttons. */
export function Actions({
  primary,
  secondary,
  hint,
}: {
  primary: Action;
  secondary?: Action;
  hint?: ReactNode;
}): ReactNode {
  const link = (
    <Link
      className={buttonVariants({variant: 'primary', size: 'lg'})}
      data-variant="primary"
      to={primary.to}
      href={primary.href}>
      {primary.label}
    </Link>
  );
  return (
    <div className={styles.actions}>
      {hint ? (
        <Hint text={hint} focusable={false}>
          {link}
        </Hint>
      ) : (
        link
      )}
      {secondary && (
        <Link
          className={buttonVariants({variant: 'secondary', size: 'lg'})}
          data-variant="secondary"
          to={secondary.to}
          href={secondary.href}>
          {secondary.label}
        </Link>
      )}
    </div>
  );
}

type Feature = {title: ReactNode; body: ReactNode; to: string};

/* Planned, each with the page that says how far along it is, and its parts
 * in order with the ones already shipped crossed off. The list is the
 * project page's "What is done and what is planned" plus what the code
 * shows unfinished: nix/gateway/images.nix and payouts.nix are empty, so no box
 * sees an official edge to trade through yet. Hivemind pools storage over
 * Docker Swarm's encrypted losos-mesh overlay (modules/cluster.nix); the
 * remaining pooling gaps are listed in nix/demo/edge-lan/CHECKLIST.md.
 * Nothing goes here that is not built or started. Once every part of a
 * card is done, the card says so; move it up to the features then. */
type Part = {done: boolean; text: ReactNode};
type Planned = Feature & {parts: Part[]};

const SOON: Planned[] = [
  {
    title: <Translate id="losos.home.soon.market.title">The market</Translate>,
    body: (
      <Translate id="losos.home.soon.market.body">
        Get paid for the disk and CPU your box lends, and buy room from other
        boxes.
      </Translate>
    ),
    parts: [
      {
        done: true,
        text: (
          <Translate id="losos.home.soon.market.coins">
            Payments in USDC, Bitcoin, Monero and Zcash
          </Translate>
        ),
      },
      {
        done: true,
        text: (
          <Translate id="losos.home.soon.market.pane">
            The Market pane on every box
          </Translate>
        ),
      },
      {
        done: false,
        text: (
          <Translate id="losos.home.soon.market.edge">
            The official LosOS edge it trades through
          </Translate>
        ),
      },
    ],
    to: '/types/official-edge',
  },
  {
    title: (
      <Translate id="losos.home.soon.pool.title">One storage pool across boxes</Translate>
    ),
    body: (
      <Translate id="losos.home.soon.pool.body">
        Boxes behind one edge lend their unused disk to one replicated pool.
      </Translate>
    ),
    parts: [
      {
        done: true,
        text: (
          <Translate id="losos.home.soon.pool.share">
            The encrypted share on each box
          </Translate>
        ),
      },
      {
        done: false,
        text: (
          <Translate id="losos.home.soon.pool.service">
            The pool's storage service on the edge
          </Translate>
        ),
      },
      {
        done: true,
        text: (
          <Translate id="losos.home.soon.pool.switch">
            The sharing switch, which opens with the market
          </Translate>
        ),
      },
    ],
    to: '/types/storage-modes',
  },
  {
    title: (
      <Translate id="losos.home.soon.secureboot.title">A signed installer</Translate>
    ),
    body: (
      <Translate id="losos.home.soon.secureboot.body">
        Firmware that trusts the LosOS certificate boots the installer with
        Secure Boot on.
      </Translate>
    ),
    parts: [
      {
        done: true,
        text: (
          <Translate id="losos.home.soon.secureboot.ready">
            An installer ready to be signed
          </Translate>
        ),
      },
      {
        done: true,
        text: (
          <Translate id="losos.home.soon.secureboot.key">
            The LosOS signing key
          </Translate>
        ),
      },
      {
        done: true,
        text: (
          <Translate id="losos.home.soon.secureboot.releases">
            A signature on every release
          </Translate>
        ),
      },
    ],
    to: '/start/secure-boot',
  },
  {
    title: (
      <Translate id="losos.home.soon.company.title">Ready setups for companies</Translate>
    ),
    body: (
      <Translate id="losos.home.soon.company.body">
        Boxes for each team, one edge for the office and the install done for
        you.
      </Translate>
    ),
    parts: [
      {
        done: true,
        text: (
          <Translate id="losos.home.soon.company.setup">
            The company setup, with the office's own edge
          </Translate>
        ),
      },
      {
        done: true,
        text: (
          <Translate id="losos.home.soon.company.image">
            An edge image attached to every release
          </Translate>
        ),
      },
      {
        done: false,
        text: (
          <Translate id="losos.home.soon.company.package">
            Selling it as a package
          </Translate>
        ),
      },
    ],
    to: '/types/company-edge',
  },
];

/* `children`, when a page gives any, sit between the heading and the
 * cards. */
export function Soon({children}: {children?: ReactNode}): ReactNode {
  return (
    <section className={styles.section}>
      <h2 className={styles.sectionTitle}>
        <Translate id="losos.home.soon.title">Coming soon</Translate>
      </h2>
      {children}
      <div className={styles.soonGrid}>
        {SOON.map((f, i) => {
          const shipped = f.parts.every((p) => p.done);
          return (
            <Link key={i} to={f.to} className={clsx(styles.tile, styles.soon)}>
              <span className={clsx(styles.soonChip, shipped && styles.soonChipDone)}>
                {shipped ? (
                  <Translate id="losos.home.soon.chip.done">Done</Translate>
                ) : (
                  <Translate id="losos.home.soon.chip">Soon</Translate>
                )}
              </span>
              <h3 className={styles.itemTitle}>
                {shipped ? <s>{f.title}</s> : f.title}
              </h3>
              <p className={styles.itemBody}>{f.body}</p>
              <ul className={styles.parts}>
                {f.parts.map((p, j) => (
                  <li key={j} className={clsx(styles.part, p.done && styles.partDone)}>
                    {p.done ? (
                      <>
                        <span className={styles.srOnly}>
                          <Translate id="losos.home.soon.done">Done:</Translate>{' '}
                        </span>
                        <s>{p.text}</s>
                      </>
                    ) : (
                      p.text
                    )}
                  </li>
                ))}
              </ul>
            </Link>
          );
        })}
      </div>
    </section>
  );
}

export function Requirements(): ReactNode {
  return (
    <section className={styles.section}>
      <div className={styles.needs}>
        <h2 className={styles.sectionTitle}>
          <Translate id="losos.home.needs.title">What you need</Translate>
        </h2>
        <ul className={styles.needsList}>
          <li>
            <Translate id="losos.home.needs.cpu">
              A machine with a 64-bit Intel or AMD processor (x86_64) and UEFI
              or BIOS firmware.
            </Translate>
          </li>
          <li>
            <Translate id="losos.home.needs.memory">
              At least 4 GiB of memory and one disk of 40 GiB or more.
            </Translate>
          </li>
          <li>
            <Translate id="losos.home.needs.tpm">
              Ideally a TPM 2.0 chip, which most office mini-PCs have. Without
              one the box still installs and unlocks with a key file.
            </Translate>
          </li>
          <li>
            <Translate id="losos.home.needs.install">
              For the install only: a USB stick of 2 GiB, a wired network with
              internet access, a screen and a keyboard.
            </Translate>
          </li>
        </ul>
        <p className={styles.warning}>
          <Translate id="losos.home.needs.arm">
            LosOS runs on x86_64 only. It does not install on ARM machines,
            and in particular not on Apple Silicon (M-series) Macs.
          </Translate>
        </p>
        <p className={styles.prose}>
          <Translate id="losos.home.needs.vm">
            You can try it in a virtual machine first. QEMU, virt-manager and
            VirtualBox all work.
          </Translate>
        </p>
      </div>
    </section>
  );
}
