import React, {type ComponentProps, type ReactNode} from 'react';

/* A Markdown table inside its scrolling box (see .hb-table in custom.css). */
export default function Table(props: ComponentProps<'table'>): ReactNode {
  return (
    <div className="hb-table">
      <table {...props} />
    </div>
  );
}
