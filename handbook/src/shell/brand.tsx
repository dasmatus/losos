import React, {useEffect, type ReactNode} from 'react';
import Link from '@docusaurus/Link';
import useBaseUrl from '@docusaurus/useBaseUrl';
import {Tooltip, TooltipContent, TooltipTrigger} from '@/components/ui/tooltip';
import {logoTip, useHalloween} from '@site/src/lib/logo';

/* The head of the sidebar, as the box draws it (app-sidebar.tsx): the
 * salmon, which says what it is in the web UI's tooltip, then the name
 * on two lines where the box puts its own name and status. On 31 October
 * the picture is the plate of salmon, and the tab's icon follows. */
export default function Brand({title}: {title: string}): ReactNode {
  const halloween = useHalloween();
  const salmon = useBaseUrl('/img/losos.png');
  const plate = useBaseUrl('/img/losos-halloween.png');
  const home = useBaseUrl('/');
  const tip = logoTip(halloween);
  useEffect(() => {
    if (!halloween) return;
    document
      .querySelectorAll<HTMLLinkElement>('link[rel="icon"]')
      .forEach((icon) => (icon.href = plate));
  }, [halloween, plate]);
  return (
    <>
      <Tooltip>
        <TooltipTrigger
          render={
            <Link
              to={home}
              aria-label={tip}
              className="inline-flex shrink-0 rounded-full focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
            />
          }
        >
          <img src={halloween ? plate : salmon} alt="LosOS" width={32} height={32} className="size-8" />
        </TooltipTrigger>
        <TooltipContent side="right" align="center" className="max-w-[22rem]">
          {tip}
        </TooltipContent>
      </Tooltip>
      <Link
        to={home}
        className="flex min-w-0 flex-col leading-tight text-ink hover:no-underline group-data-[collapsible=icon]/sidebar:hidden"
      >
        <span className="truncate text-[14px] font-semibold">LosOS</span>
        <span className="truncate text-[12.5px] text-muted">{title}</span>
      </Link>
    </>
  );
}
