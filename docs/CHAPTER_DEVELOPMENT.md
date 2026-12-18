# Campaign data

The six entries in content/chapters/chapters.ron pair with endings.ron in order. Each chapter_NN folder supplies five RON missions and five layouts. A mission holds its title, location, dialogue and three objective labels. The ending tuple holds the boss name, closing title and line of dialogue.

Map rows are 30 ASCII cells by 14 rows. Use . for floor, # for solid walls and c for destructibles. Sector two mirrors the layout horizontally and sector three vertically. Outside walls are automatic. Keep entrances and exits connected in all orientations. Chapter 1 starts with a pistol and one guard, followed by two guards and an ammo safe. Other chapters begin fully equipped.

Changing the chapter count requires updating CHAPTERS and migrating the profile completion array. Preserve the order of shipped chapters because saves reference zero-based indices. Run cargo test --test missions --locked and the packaged smoke test after content changes.
