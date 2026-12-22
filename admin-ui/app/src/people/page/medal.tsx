/** The emoji on its medal, in the person's own colour. */
export function Medal({ emblem, small = false }: { emblem: string; small?: boolean }) {
  return (
    <span
      aria-hidden="true"
      className={
        small
          ? "flex size-7 shrink-0 items-center justify-center rounded-full bg-person-wash text-[15px] leading-none"
          : "flex size-12 shrink-0 items-center justify-center rounded-full bg-person-wash text-[24px] leading-none ring-1 ring-person/25"
      }
    >
      {emblem}
    </span>
  );
}
