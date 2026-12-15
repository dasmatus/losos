import MDXComponents from '@theme-original/MDXComponents';
import {Table} from '@/components/ui/table';

/* A Markdown table is the web UI's Table (admin-ui/app/src/components/ui/
 * table.tsx): its box scrolls sideways when the table is wider than the
 * page, on a phone above all, so the page itself never does. */
export default {
  ...MDXComponents,
  table: Table,
};
