import React, {type ReactNode} from 'react';
import Translate from '@docusaurus/Translate';
import {noise} from '../../lander/math';
import {Ask, Ground} from '../ask';
import {cells, play} from './plays/disk';

export function DiskAsk(): ReactNode {
  return (
    <Ask
      ground={Ground.Deep}
      law={<Translate id="losos.companies.ask.disk.law">GDPR Art. 32(1)(a)</Translate>}
      play={play}
      title={<Translate id="losos.companies.ask.disk.title">Is personal data encrypted?</Translate>}
      answer={
        <Translate id="losos.companies.ask.disk.answer">
          Yes. The data volume is encrypted and its key is sealed in the
          machine's own TPM chip. Pull the disk, plug it in elsewhere, and
          all you get is noise.
        </Translate>
      }>
      <path fill="#3d5866" d="M60 120h400l16 40H44z" />
      <path fill="#18262e" d="M44 160h432v210H44z" />
      <path fill="#3d5866" d="M84 200h150v16H84zM84 234h150v16H84zM84 268h150v16H84z" />
      <circle fill="var(--led)" cx="110" cy="330" r="9" />
      <path
        fill="#c79a3e"
        d="M286 196h12v8h-12zM286 216h12v8h-12zM286 236h12v8h-12zM350 196h12v8h-12zM350 216h12v8h-12zM350 236h12v8h-12z"
      />
      <path fill="#eaf5f6" d="M296 186h56v68h-56z" />
      <path
        fill="#0a4d58"
        d="M312 214v-6a12 12 0 0 1 24 0v6h4v22h-32v-22zm6 0h12v-6a6 6 0 0 0-12 0z"
      />
      <text data-part="key" x="324" y="322" textAnchor="middle">
        <Translate id="losos.companies.ask.disk.key">The key stays here</Translate>
      </text>
      <g data-part="disk" transform="translate(440 545)">
        <path fill="#0b2228" d="M-124-160h248V0h-248z" />
        <path fill="#9aa7b3" d="M-124-160h248v8h-248zM-60-8h120V6H-60z" />
        {cells.map(({column, row}) => (
          <rect
            key={`${column} ${row}`}
            data-part="cell"
            x={-107 + column * 20}
            y={-140 + row * 15}
            width="16"
            height="11"
            fill="#eaf5f6"
            opacity={(noise(row, column) * 0.85).toFixed(3)}
          />
        ))}
      </g>
    </Ask>
  );
}
