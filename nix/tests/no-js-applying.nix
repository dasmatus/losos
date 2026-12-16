# The no-JS pages applying a change, its rebuild and its end, then signing
# out: the screen plans nix/tests/no-js.nix runs once the box is signed in.
{
  heading,
  gpu,
  gpuSwitch,
  overview,
  personMenu,
  signInPage,
}:
[
  {
    name = "applying";
    path = "/settings/hardware";
    waitFor = gpu;
    steps = [
      { click = gpuSwitch; }
      {
        click = {
          role = "button";
          name = "Apply";
        };
      }
      { waitText = "Applying your changes"; }
      # The page reloads itself every few seconds while the rebuild
      # runs; under emulation a screenshot takes longer than that.
      { stay = true; }
    ];
  }
  {
    name = "applied";
    path = "/settings/hardware";
    waitFor = heading "Hardware";
    steps = [
      {
        waitFor = {
          text = "Changes applied";
        };
        timeout = 600000;
      }
    ];
  }
  {
    name = "signed-out";
    path = "/";
    waitFor = overview;
    steps = [
      { click = personMenu; }
      {
        click = {
          role = "menuitem";
          name = "Sign out";
        };
      }
      { waitFor = signInPage; }
    ];
  }
]
