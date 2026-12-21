import { Button, Card, Chip, ChipRow, Desc, StatusDot } from 'losos-ds';

export const ServiceUp = () => (
  <div style={{ width: 280 }}>
    <Card title="LosOS Cloud" status={<StatusDot state="up" label="Up" />}>
      <Desc>Files, calendar, and contacts for this household.</Desc>
      <ChipRow><Chip>philae.local/cloud</Chip></ChipRow>
      <Button variant="outline" href="#cloud">Open</Button>
    </Card>
  </div>
);

export const ServiceDown = () => (
  <div style={{ width: 280 }}>
    <Card title="LosOS Repos" status={<StatusDot state="down" label="Down" />}>
      <Desc>Git hosting for the projects that stay home.</Desc>
      <ChipRow><Chip>philae.local/repos</Chip></ChipRow>
      <Button variant="outline" href="#repos">Open</Button>
    </Card>
  </div>
);

export const Minimal = () => (
  <div style={{ width: 280 }}>
    <Card title="Tahoe-LAFS" status={<StatusDot state="checking" label="Checking…" />}>
      <Desc>Neighborhood mesh storage.</Desc>
    </Card>
  </div>
);
