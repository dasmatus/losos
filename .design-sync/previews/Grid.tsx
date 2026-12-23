import { Button, Card, Chip, ChipRow, Desc, Grid, StatusDot } from 'losos-ds';

export const ServiceCards = () => (
  <Grid>
    <Card title="LosOS Cloud" status={<StatusDot state="up" label="Up" />}>
      <Desc>Files, calendar, and contacts for this household.</Desc>
      <ChipRow><Chip>philae.local/cloud</Chip></ChipRow>
      <Button variant="outline" href="#cloud">Open</Button>
    </Card>
    <Card title="LosOS Repos" status={<StatusDot state="down" label="Down" />}>
      <Desc>Git hosting for the projects that stay home.</Desc>
      <ChipRow><Chip>philae.local/repos</Chip></ChipRow>
      <Button variant="outline" href="#repos">Open</Button>
    </Card>
    <Card title="Tahoe-LAFS" status={<StatusDot state="checking" label="Checking…" />}>
      <Desc>Neighborhood mesh storage.</Desc>
      <ChipRow><Chip>:3456</Chip></ChipRow>
    </Card>
  </Grid>
);
