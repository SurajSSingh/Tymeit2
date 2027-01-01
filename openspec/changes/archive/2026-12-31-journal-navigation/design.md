# Design

## Approach

Use a scrolling journal between the board controls and the quick note. Put navigation below the note on phones and beside the journal on desktop. Svelte reads the existing series for the selected day. A logged value or running timer gives a tracker its colour. Rust and storage stay unchanged.

## Tried

The original phone screenshot placed the bottom bar over a row of trackers. I tried a 320 by 568 viewport with separate grid rows for a long list, a 60 pixel composer and 68 pixels of navigation. Clicking the last entry scrolled its bottom edge to pixel 440, exactly where the composer began. I also tried the Self Care template on [Nomie 6](https://6.nomie.app/) in local storage. Saving Mood at 3 changed the tile from white to violet. At 1280 pixels the board had five columns, a final add tile and a compact note field. At 390 pixels it had two columns and the note field stayed visible in Timeline. Keep the controls in the layout so their actual height determines the space for the list.

## Decisions

Follow the [Nomie board](https://github.com/open-nomie/nomie6-oss/blob/master/public/screenshots/track-screenshot.png) and its [desktop layout](https://github.com/open-nomie/nomie6-oss/blob/master/src/domains/layout/layout.svelte). Keep Tymeit's four views, labelled boards, import and date controls. A muted canvas and neutral idle cards make logged values easier to find. Show values in text too.

## Risks

Long board names can squeeze search. Allow the boards to scroll horizontally and let search take its own row on small screens. Check the smallest view with a long label, a running timer and dark mode.

## Open questions

None
