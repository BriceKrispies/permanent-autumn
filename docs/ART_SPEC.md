# Permanent Autumn: visual specification

Governing image: a painted reference of Cider Hill (1672x941). Figures below come from
`python tools/measure_reference.py <image>`; run it on captures to compare.

## Measured from the reference

| Property | Value |
|---|---|
| Luma percentiles 1/10/25/50/75/90/99 | .05 .13 .24 .44 .65 .80 .93 |
| Mean chroma (max-min) | 0.23 |
| Mean colour | #886f64, warm overall with a blue sky and blue shadows |
| Sky | #5d89ca, darker and more saturated toward the zenith |
| Cloud lit / underside | #fce8d4 / #b9b4c4 |
| Mountains near / far | #607b9e / #8293b1, two or three flat planes, forest texture on the nearest |
| Vermilion canopy light / mid / core | #f16b48 / #9a3f34 / #3c2928 |
| Golden canopy light / mid / core | #fdc254 / #c8762c / #443018 |
| Lit limestone / road | #fce5ca / #dfb69e |
| Road in shadow | #5a5c70: hue turns blue, value halves |
| Bark | #3f2f2a with #dc8544 rim light |
| Indigo cloth | #3b3a56, pattern in #d9b27a |
| HUD ink / ivory / health / resource | #141826 / #f3e3c3 / #b5302c / #46b7a4 |

## What makes it look the way it does

1. **Ink.** Near-black brown contour and interior crease lines, thicker on near objects, absent beyond the middle
   distance. Bark, wood and stone carry drawn hatching that follows the form.
2. **Clumped foliage.** Canopies are 8-20 overlapping rounded masses. Each mass is lit on top, saturated in the
   middle, near-black in the gaps. Individual leaves read only at the silhouette and in highlights.
3. **Two-tone light with a soft edge.** Warm key from upper left behind the viewer's left shoulder; shadow is
   never grey, always slate-indigo. Leaf shadow dapples the road.
4. **Value planes.** Foreground: full contrast. Middle distance: lifted blacks. Horizon: blue planes.
5. **Irregularity.** No straight long edge: rooflines sag, stones vary in size, tint and angle.
6. **Negative space.** Sky and road are calm so the enemy silhouette in the middle reads at once.

## Reference composition (camera `ref`)

Eye height 1.65 m on the road centre, horizon at 47% of height, vertical FOV about 58 degrees at 16:9.
Windmill centred at x 24%, its sails 1-50% high. Bridge 0-31%, y 40-58%. Stream lower left. Hero apple tree fills
the upper right, trunk at x 88%. Cottages at x 57-77%. Scarecrow at x 52%, feet y 65%, height 33% of frame.
Pumpkin crawlers at x 43% and 63%. Left hand spans x 21-34%, y 50-76%; staff head at x 83%, y 25-50%.

## HUD

Ink panels with an irregular ivory keyline set inside the edge and torn, printed outer edges. Serif lettering with
flared terminals. Layout as section 15 of the mandate and the reference: region panel top left, item row top
centre, time and coin beside a circular map top right, portrait and bars bottom left, four ability plates bottom
centre with key caps, seed counter bottom right, four-petal crosshair. Safe margin 1% of height.

## Region identities

| Region | Key light | Dominant hues | Counter hue |
|---|---|---|---|
| Cider Hill | mid-morning, warm white | vermilion, wheat gold, ivory | clear blue |
| Bellweather Village | late afternoon amber | plaster ivory, crimson bunting, slate roofs | canal turquoise |
| The Amberwood | shafts through canopy | amber, moss, umber | cool spore mint |
| The High Abbey | high cold sun | limestone, slate, rust ivy | frost blue |
| The Last Orchard | low gold, long shadows | gold grass, pale gold leaf | encroaching winter violet-blue |
