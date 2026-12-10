# ROADMAP 071 token changes

Base `6b132ca`. RGB values use opaque 8-bit sRGB. Ratios are computed before display rounding. The audit includes the default theme as well as the 12 registered packs, each in both modes.

## Soft badge text

The Badge paints the named soft fill with the status tone's resolved `soft_fg`. Before 071 this ink was always the strong status colour. If it falls below 4.5:1, the resolver searches 64 mixing steps toward a readable theme ink and checks the rounded RGB. This preserves the status tint without moving the soft fill or the strong status token for Task A. The table compares the base ink with the final rendered ink, including the info changes from Task C. These are derived inks and add no JSON fields.

| Pack | Mode | Derived ink | Before → after | Contrast on soft fill | Reason |
|---|---|---|---|---:|---|
| default | light | `success.soft_fg` | #16A34A → #14843F | 3.1484 → 4.5573 | AA on soft fill |
| default | light | `warning.soft_fg` | #D97706 → #AD610A | 3.0721 → 4.5090 | AA on soft fill |
| default | light | `danger.soft_fg` | #DC2626 → #D92626 | 4.4148 → 4.5111 | AA on soft fill |
| default | light | `info.soft_fg` | #2563EB → #0B63EB | 4.7493 → 4.8258 | Follows the revised info swatch |
| apple | light | `success.soft_fg` | #299D46 → #217D38 | 3.1549 → 4.6722 | AA on soft fill |
| apple | light | `warning.soft_fg` | #C97500 → #A35F00 | 3.1568 → 4.5370 | AA on soft fill |
| apple | light | `danger.soft_fg` | #FF3B30 → #CB2F26 | 3.0508 → 4.5450 | AA on soft fill |
| apple | light | `info.soft_fg` | #0692D2 → #0577AB | 3.1535 → 4.5068 | AA on soft fill |
| dracula | light | `success.soft_fg` | #05A42D → #107E30 | 2.9279 → 4.5949 | AA on soft fill |
| dracula | light | `warning.soft_fg` | #899406 → #6E7614 | 3.0882 → 4.5639 | AA on soft fill |
| dracula | light | `danger.soft_fg` | #FF4A4A → #B84043 | 2.7596 → 4.5347 | AA on soft fill |
| dracula | light | `info.soft_fg` | #039ABA → #0F7791 | 2.9277 → 4.5594 | AA on soft fill |
| gruvbox | light | `success.soft_fg` | #79740E → #716D13 | 4.0756 → 4.5130 | AA on soft fill |
| gruvbox | light | `warning.soft_fg` | #A17219 → #866321 | 3.4870 → 4.5056 | AA on soft fill |
| gruvbox | light | `danger.soft_fg` | #CC241D → #BC2620 | 4.0633 → 4.5376 | AA on soft fill |
| gruvbox | light | `info.soft_fg` | #458588 → #426C6E | 3.3438 → 4.6080 | AA on soft fill after C |
| gruvbox | dark | `success.soft_fg` | #98971A → #9D9B24 | 4.2840 → 4.5185 | AA on soft fill |
| gruvbox | dark | `info.soft_fg` | #519C9F → #519CB9 | 4.5017 → 4.6380 | Follows the revised info swatch |
| high-contrast | light | `info.soft_fg` | #003399 → #004183 | 9.1086 → 8.4515 | Follows the revised info swatch |
| high-contrast | dark | `info.soft_fg` | #1AEBFF → #1AD1FF | 10.6210 → 8.5789 | Follows the revised info swatch |
| material | light | `success.soft_fg` | #387737 → #387637 | 4.4979 → 4.5537 | AA on soft fill |
| material | light | `info.soft_fg` | #6750A4 → #4D53A4 | 4.9797 → 5.2559 | Follows the revised info swatch |
| material | dark | `info.soft_fg` | #D0BCFF → #B6BEFF | 10.1308 → 9.7024 | Follows the revised info swatch |
| nord | light | `success.soft_fg` | #6B8C4F → #566E4A | 3.0692 → 4.5230 | AA on soft fill |
| nord | light | `warning.soft_fg` | #AA7B1D → #876727 | 3.2588 → 4.5303 | AA on soft fill |
| nord | light | `danger.soft_fg` | #B24852 → #A44650 | 4.1174 → 4.5457 | AA on soft fill |
| nord | light | `info.soft_fg` | #408DA3 → #3A6E81 | 3.0758 → 4.5856 | AA on soft fill |
| one-dark | light | `success.soft_fg` | #50A14F → #467449 | 2.6997 → 4.5887 | AA on soft fill |
| one-dark | light | `warning.soft_fg` | #C18401 → #89661B | 2.7696 → 4.5708 | AA on soft fill |
| one-dark | light | `danger.soft_fg` | #DD3121 → #BE3327 | 3.7190 → 4.5686 | AA on soft fill |
| one-dark | light | `info.soft_fg` | #0184BC → #10709C | 3.4646 → 4.5604 | AA on soft fill |
| solarized | light | `success.soft_fg` | #798B00 → #62733B | 3.3357 → 4.5520 | AA on soft fill |
| solarized | light | `warning.soft_fg` | #A47C00 → #736C3C | 3.2946 → 4.5679 | AA on soft fill |
| solarized | light | `danger.soft_fg` | #D72724 → #C03130 | 4.0114 → 4.5305 | AA on soft fill |
| solarized | light | `info.soft_fg` | #269189 → #407374 | 3.2408 → 4.5391 | AA on soft fill |
| solarized | dark | `danger.soft_fg` | #E25754 → #DC5F5C | 4.4425 → 4.5274 | AA on soft fill |
| ubuntu | light | `success.soft_fg` | #0E864E → #0E7D49 | 4.0290 → 4.5170 | AA on soft fill |
| ubuntu | light | `warning.soft_fg` | #CB7D00 → #9D6204 | 2.9410 → 4.5515 | AA on soft fill |
| ubuntu | light | `danger.soft_fg` | #DA2222 → #CA2121 | 4.0346 → 4.5533 | AA on soft fill |
| ubuntu | light | `info.soft_fg` | #0073E5 → #0265C7 | 3.7306 → 4.6357 | AA on soft fill |
| windows10 | light | `danger.soft_fg` | #E81123 → #D20F20 | 3.9209 → 4.6438 | AA on soft fill |
| windows10 | light | `info.soft_fg` | #0078D4 → #006FAB | 3.7677 → 4.5243 | AA on soft fill after C |
| windows10 | dark | `info.soft_fg` | #4CC2FF → #4CDCFF | 8.4185 → 10.4456 | Follows the revised info swatch |
| windows11 | light | `info.soft_fg` | #0067C0 → #0067A6 | 4.5487 → 4.8231 | Follows the revised info swatch |
| windows11 | dark | `info.soft_fg` | #4CC2FF → #4CDCFF | 8.4185 → 10.4456 | Follows the revised info swatch |

## Button state fills

Each state is compared against its family's rest fill. A larger ratio alone can point in the wrong direction. The 062 gate also requires the same rest ink to gain contrast, with pressed at least as far from rest as hover. New hover colours follow the rest hue toward a lighter or darker endpoint. New pressed colours add a further visible step. The text column uses the actual primary or danger ink selection for that final state.

| Pack | Mode | Token | Before → after | Contrast vs rest | Final text contrast | Reason |
|---|---|---|---|---:|---:|---|
| default | dark | `primary_pressed` | #4A7AE7 → #7EA6F2 | 1.2433 → 1.3265 | 7.6020 | Move away from the rest ink |
| default | dark | `danger_hover` | #FC8181 → #F98686 | 1.1323 → 1.1568 | 7.7417 | Clear the hover step |
| default | dark | `danger_pressed` | #EB5050 → #F98F8F | 1.3099 → 1.2321 | 8.2453 | Move away from the rest ink |
| high-contrast | dark | `primary_hover` | #66F2FF → #8BF5FF | 1.0931 → 1.1553 | 16.6028 | Clear the hover step |
| high-contrast | dark | `primary_pressed` | #00CCE0 → #ABF8FF | 1.3414 → 1.2248 | 17.6025 | Move away from the rest ink |
| high-contrast | dark | `danger_pressed` | #EB4254 → #FF939E | 1.3621 → 1.3387 | 9.9192 | Move away from the rest ink |
| material | dark | `primary_hover` | #DACBFF → #DCCEFF | 1.1338 → 1.1621 | 8.9650 | Clear the hover step |
| material | dark | `primary_pressed` | #A091C9 → #E2D5FF | 1.6674 → 1.2335 | 9.5159 | Move away from the rest ink |
| material | dark | `danger_hover` | #F7C8C5 → #F5CBC8 | 1.1402 → 1.1594 | 8.9294 | Clear the hover step |
| material | dark | `danger_pressed` | #B3261E → #F7D3D1 | 3.8282 → 1.2353 | 9.5146 | Move away from the rest ink |
| windows10 | dark | `primary_hover` | #66CDFF → #73CFFF | 1.1217 → 1.1557 | 12.0981 | Clear the hover step |
| windows10 | dark | `primary_pressed` | #0078D4 → #83D5FF | 2.2574 → 1.2349 | 12.9268 | Move away from the rest ink |
| windows10 | dark | `danger_pressed` | #E81123 → #FFBCC3 | 2.2807 → 1.2793 | 13.2333 | Move away from the rest ink |
| windows11 | light | `primary_hover` | #1975C7 → #005DAE | 1.1916 → 1.1650 | 6.6101 | Move away from the rest ink |
| windows11 | light | `danger_hover` | #B42719 → #B22719 | 1.1432 → 1.1602 | 6.5682 | Clear the hover step |
| windows11 | dark | `primary_hover` | #66CDFF → #73CFFF | 1.1217 → 1.1557 | 12.0981 | Clear the hover step |
| windows11 | dark | `primary_pressed` | #0078D4 → #83D5FF | 2.2574 → 1.2349 | 12.9268 | Move away from the rest ink |
| windows11 | dark | `danger_pressed` | #C42B1C → #FFBCC3 | 2.7887 → 1.2793 | 13.2333 | Move away from the rest ink |

## Primary and info swatches

Only the info token moves. The distance is the Euclidean distance between the three normalized sRGB channels used by the 062 chart palette tests. Its 0.10 floor corresponds to about 26 levels in one 8-bit channel. This is a palette distinction heuristic. The independent 3:1 graphic contrast gates still apply to both supporting surfaces.

| Pack | Mode | Token | Before → after | Distance from primary | Info contrast on surface / background | Reason |
|---|---|---|---|---:|---:|---|
| default | light | `info` | #2563EB → #0B63EB | 0.0000 → 0.1020 | 5.2518 / 5.0691 | Separate identical swatches |
| gruvbox | light | `info` | #458588 → #45868A | 0.0941 → 0.1020 | 3.0433 / 3.6796 | Separate near-match |
| gruvbox | dark | `info` | #519C9F → #519CB9 | 0.0000 → 0.1020 | 3.7579 / 4.7781 | Separate identical swatches |
| high-contrast | light | `info` | #003399 → #004183 | 0.0000 → 0.1023 | 9.2434 / 10.0775 | Separate identical swatches |
| high-contrast | dark | `info` | #1AEBFF → #1AD1FF | 0.0000 → 0.1020 | 10.7433 / 11.6081 | Separate identical swatches |
| material | light | `info` | #6750A4 → #4D53A4 | 0.0000 → 0.1026 | 6.6308 / 6.6308 | Separate identical swatches |
| material | dark | `info` | #D0BCFF → #B6BEFF | 0.0000 → 0.1023 | 9.6240 / 9.6240 | Separate identical swatches |
| windows10 | light | `info` | #0078D4 → #0078BA | 0.0000 → 0.1020 | 4.3055 / 4.7775 | Separate identical swatches |
| windows10 | dark | `info` | #4CC2FF → #4CDCFF | 0.0000 → 0.1020 | 8.7574 / 10.0774 | Separate identical swatches |
| windows11 | light | `info` | #0067C0 → #0067A6 | 0.0000 → 0.1020 | 5.8136 / 5.4216 | Separate identical swatches |
| windows11 | dark | `info` | #4CC2FF → #4CDCFF | 0.0000 → 0.1020 | 8.7574 / 10.0774 | Separate identical swatches |
