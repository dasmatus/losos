import React, {type ReactNode} from 'react';
import {useColorMode} from '@docusaurus/theme-common';
import useIsBrowser from '@docusaurus/useIsBrowser';
import {ToggleGroup, ToggleGroupItem} from '@/components/ui/toggle-group';
import {LanguagePicker} from '@/components/ui/language-picker';
import {KeylineIcon} from '@/lib/icon';
import {useT} from '@/lib/i18n-react';
import {PlainLanguages, PlainTheme} from './plain';
import {Monitor, Moon, Sun} from '@keyline-icons/react';

/* The foot of the sidebar: the web UI's Auto / Light / Dark toggle group
 * and its language picker, the two controls the box keeps in the same
 * place, with the box's own labels. Docusaurus keeps the colour choice;
 * "system" is its name for Auto. The language opens this page's copy in
 * the other language. Gone on the rail, where there is no room. */
export default function Appearance({rail}: {rail: boolean}): ReactNode {
  const t = useT();
  const isBrowser = useIsBrowser();
  const {colorModeChoice, setColorMode} = useColorMode();
  if (rail) return null;
  const choices = [
    {value: 'system', label: t('ui.theme.auto'), icon: Monitor},
    {value: 'light', label: t('ui.theme.light'), icon: Sun},
    {value: 'dark', label: t('ui.theme.dark'), icon: Moon},
  ];
  return (
    <div className="flex flex-wrap items-center gap-2">
      <ToggleGroup
        className="hb-js"
        aria-label={t('ui.theme.label')}
        value={isBrowser ? (colorModeChoice ?? 'system') : 'system'}
        onValueChange={(next) => setColorMode(next === 'light' || next === 'dark' ? next : null)}
        size="icon"
      >
        {choices.map((choice) => (
          <ToggleGroupItem key={choice.value} value={choice.value} aria-label={choice.label} title={choice.label}>
            <KeylineIcon icon={choice.icon} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          </ToggleGroupItem>
        ))}
      </ToggleGroup>
      <PlainTheme choices={choices} />
      <LanguagePicker auto={false} className="hb-js min-w-0" />
      <PlainLanguages />
    </div>
  );
}
