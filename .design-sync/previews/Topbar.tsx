import { Topbar } from 'losos-ds';

export const WithLinks = () => (
  <Topbar brand="losos" href="#">
    <a href="#cloud">LosOS Cloud</a>
    <a href="#repos">LosOS Repos</a>
    <a href="#settings">Settings</a>
  </Topbar>
);

export const Minimal = () => <Topbar brand="losos" href="#" />;
