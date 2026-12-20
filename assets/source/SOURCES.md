# Video sources

All three clips: Pixabay, uploader BoVibol, Pixabay Content License (free commercial use, no attribution required; do not redistribute unmodified as standalone stock).

| File | Pixabay page |
|---|---|
| kitten-lying-116190.mp4 | https://pixabay.com/videos/cat-kitten-pet-animal-green-screen-116190/ |
| kitten-lying-lookup-117331.mp4 | https://pixabay.com/videos/cat-kitten-tabby-animal-pet-117331/ |
| kitten-sitting-117426.mp4 | https://pixabay.com/videos/cat-kitten-domestic-cat-feline-117426/ |

Downloaded 2026-12-20. 1920x1080, 30 fps, green screen.

**The raw videos are not in this repository.** The Pixabay license does not allow
redistributing them unmodified, so only the processed clips in `src/clips/` are
included. To rebuild the clips, download the three videos from the pages above
and save them here under the file names in the table, then run
`scripts/build-clips.sh`.

## AI-generated

- `assets/ai/kitten-walk-ai.mp4`: the walk. Made on Higgsfield with Kling 4.5 Preview (image to video) from a frame of `kitten-sitting-117426.mp4` (`assets/ai/kedi-referans.png`). 3.942–5.442 s is used as the walk loop.

- `assets/ai/kitten-sleep-ai.mp4`: also made on Higgsfield (Kling 4.5 Preview, image to video) from
  `assets/ai/kedi-referans.png`: the kitten lies down, curls up and closes its eyes.
  Used for the `settle` (1.7–4.6 s) and `sleep` (4.6–5.7 s, ping-pong) clips.
