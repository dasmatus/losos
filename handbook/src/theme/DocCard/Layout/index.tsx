import React, {type ReactNode} from 'react';
import clsx from 'clsx';
import Link from '@docusaurus/Link';
import {ThemeClassNames} from '@docusaurus/theme-common';
import type {Props} from '@theme/DocCard/Layout';
import {Hint} from '@/components/hint';
import {SidebarMenuIcon} from '@/components/ui/sidebar';
import {KeylineIcon} from '@/lib/icon';
import {FileText, Folder} from '@keyline-icons/react';

/* A chapter's list of pages: each a card with a glyph tile, as the box
 * draws an entry, and the page's name. What the page covers is not grey
 * text under the name: it is the web UI's hint (components/hint.tsx), a
 * tooltip on the name, and a hidden copy for a screen reader. */
export default function DocCardLayout({item, className, href, title, description}: Props): ReactNode {
  const glyph = item.type === 'category' ? Folder : FileText;
  const name = <span className="hb-card__title">{title}</span>;
  return (
    <Link
      href={href}
      className={clsx('card hb-card', ThemeClassNames.docs.docCard.container, className)}
    >
      <SidebarMenuIcon>
        <KeylineIcon icon={glyph} size={13} strokeWidth={1.5} color="currentColor" />
      </SidebarMenuIcon>
      {description ? (
        <Hint text={description} focusable={false}>
          {name}
        </Hint>
      ) : (
        name
      )}
    </Link>
  );
}
