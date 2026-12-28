---
title: An app tile gives 404
sidebar_position: 8
slug: /troubleshooting/app-tile-404
---

# An app tile gives 404

<div className="losos-symptom">

**What you see:** clicking **Files**, **Photos** or **Code** on the
Overview, or an old bookmark, opens a "Not Found" page.

</div>

![The Store: your apps, the apps on the box, and the pages under Store in the sidebar.](../img/apps.png)

## "Not Found" from an app tile

- **The app is off.** **Files** and **Photos** open LosOS Cloud, which
  `losos.cloud.enable` on the **Advanced** pane turns on and off. **Code**
  opens LosOS Repos, which the **Store** pane turns on and off.
- **The box has just started.** LosOS Cloud opens a few seconds after the box
  has started. Wait and reload.

## "Not Found" from an old bookmark

Bookmarks from before LosOS Cloud open pages that no longer exist. Open
`https://<name>.local/cloud/` instead. The LosOS app is not affected.
