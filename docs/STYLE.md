# Style guide of the worlds

One hand drew both worlds. If two pictures side by side look like two different games, the
newer one is wrong.

**Scene.** 480x300 logical pixels, a cut-away house seen from the side: three floors, six rooms,
a staircase in the middle (`guild_core::layout`, picture: `cargo run -p guild-kit --example plan`).
Shown enlarged 2-4 times, so every pixel is visible: no stray pixels, no noise.

**Creatures come first.** They are 14 wide and about 20 high, bright, with a dark outline. The
room is their stage: walls are calmer, less saturated and either clearly darker or clearly
lighter than every creature colour. Nothing important or busy at creature height behind the
spots. Bubbles take the 16 pixels above a head.

**Light** comes from the upper left. Things are lighter on their top and left edges and darker
at the right and bottom. Lamps, windows, fires and screens make visible pools of light on
walls and floor (painted into the still layer; only flicker is live).

**Outline.** Creatures, things in hands and the furniture people use: 1 pixel, dark, tinted by
the colour of the thing (never pure black). Walls, floors, windows and far decoration: no
outline, told apart by tone.

**Colour.** Three to five tones per material, shadows shift to violet, lights to yellow
(`canvas::shade`, `canvas::tint`). No pure black, white or grey.

**Texture** is planned: planks, bricks, tiles with a few lighter or darker ones, a worn spot;
2x2 dithering only for large soft gradients. Big empty walls get panelling, beams, arches,
pictures, pipes: large readable shapes, not confetti.

**Scale.** A door is 40 high, a desk 14, a chair seat 7, a shelf up to 70, a window 30-50.
Rooms are 86 high: use the height (tall shelves, hanging lamps, banners, balconies).

**Each room must be named at a glance** without text, and look lived in: three or four
telling details, one joke per room at most.

**Life.** Even with nobody inside something moves: steam, a clock hand, a candle, a cat's tail.
At most a few small areas at a time, 2-8 changes per second: an idle scene must stay cheap, so
live painting touches few pixels and changes in steps, not every frame.

**Own art only.** No characters, logos, creatures or item designs of existing games, brands or
Dungeons & Dragons books; no imitation of the Claude character.
