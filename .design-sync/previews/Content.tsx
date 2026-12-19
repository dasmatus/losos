import { Content, ContentHeader, Desc, Group, Row, Switch, StatusDot } from 'losos-ds';

export const SettingsColumn = () => (
  <div style={{ width: 560 }}>
    <Content>
      <ContentHeader title="Services">
        <StatusDot state="up" label="lososd running" />
      </ContentHeader>
      <Desc>LosOS Cloud, LosOS Repos, and Tahoe-LAFS run on philae.local.</Desc>
      <Group>
        <Row><Switch checked label="LosOS Cloud" /></Row>
        <Row><Switch checked label="LosOS Repos" /></Row>
      </Group>
    </Content>
  </div>
);

export const Narrow = () => (
  <div style={{ width: 320 }}>
    <Content>
      <ContentHeader title="General" />
      <Desc>Host name: philae.local</Desc>
    </Content>
  </div>
);
