/** One bar split into parts, drawn as SVG rects so no width is a style. */
export function SplitBar({
  parts,
}: {
  parts: readonly { value: number; fill: string; key: string }[];
}) {
  const total = parts.reduce((sum, part) => sum + part.value, 0);
  let x = 0;
  return (
    <svg
      viewBox="0 0 100 6"
      preserveAspectRatio="none"
      aria-hidden="true"
      className="block h-2 w-full"
    >
      <rect x={0} y={0} width={100} height={6} rx={3} className="fill-sunk" />
      {total > 0 &&
        parts.map((part) => {
          const width = (part.value / total) * 100;
          const rect = (
            <rect
              key={part.key}
              x={x}
              y={0}
              width={width}
              height={6}
              className={part.fill}
            />
          );
          x += width;
          return rect;
        })}
    </svg>
  );
}
