# Where the logo pictures come from

## salmon.png: the logo

A live coho salmon cut out of a NOAA Fisheries photo (Photo: NOAA
Fisheries; its use does not mean that NOAA endorses LosOS). It is kept with its
credit in [losos-project/common](https://github.com/losos-project/common),
`modules/branding/art/` (salmon.png and CREDITS.md there), which LosOS and
LosOS Desktop both draw their boot pictures from. `marks.py` takes it from
the flake's `common` input and copies it where the web pages and LosOS Login
need it. `salmon-128.png` is the same picture at 128 px.
`losos-cloud.svg` and `losos-repos.svg` embed it.

`admin-ui/app/assets/images/cursor-salmon.png` (32 px) and
`cursor-salmon@2x.png` (64 px) are the same cut-out, mirrored so the fish
points up and to the left like an arrow, turned a further 14 degrees, with a
one-pixel light edge so it reads on a dark page. They are the cursor while a
hint is open.

## plate.png: the Halloween logo

A plate of salmon, cut out of a photo taken by the project's author, who
owns it. The admin pages and the handbook show it on 31 October only.
`plate-128.png` is the same picture at 128 px.

## The LosOS app's icons

`admin-ui/app/src-tauri/icons/` is the same salmon on the admin pages'
accent colour, drawn for each platform by `make.py` there.
