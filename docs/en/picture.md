# Smooth mode and upscaling

[Back to the README](../../README.md) &emsp; [Español](../es/picture.md)

## Find the right settings

Select **Test** next to **Recommend picture settings** in **Settings → Picture and performance**. Candyplay takes about 30 seconds to check what your graphics card can handle, then recommends a picture mode and upscaler. You decide whether to use them.

## Smooth mode

Choose a mode and turn on the FPS counter under **Settings → Picture and performance**. In the player, the counter shows whether you're using Original, mpv or Lossless Scaling.

Press `I` to switch between Original and Smooth. Press `R` to replay the last ten seconds in the other mode and see the difference.

[Lossless Scaling](https://store.steampowered.com/app/993090/) is optional. If you installed it through Steam, Candyplay uses it automatically when supported.

https://github.com/user-attachments/assets/f86d2777-1b68-4663-94ae-0b2b24102a77

<p align="center"><sub>Normal speed, with 24 fps on the left and 120 fps on the right using Lossless Scaling. To see all 120 fps, set your display to 120 Hz or higher.</sub></p>

![As the camera moves toward Gojo, the paving stones move in steps on the left and more smoothly on the right.](../../.github/assets/motion.webp)

<p align="center"><sub>At half speed, it's easier to see the difference between 24 fps (left) and 96 fps (right).</sub></p>

## Upscaling

Open **More options → Picture and performance → Upscaling** while watching an episode. When upscaling a 720p video, try **Crisp** to bring out fine lines or **Sharp** for bolder outlines. Both use [ArtCNN](https://github.com/Artoriuz/ArtCNN). FSR 1, NVIDIA Image Scaling and SGSR are lighter, and they aren't limited to one brand of graphics card.

![The close-up of Gojo’s eye cycles through normal upscaling, FSR 1 and ArtCNN.](../../.github/assets/upscaling.webp)

<p align="center"><sub>Compare Gojo’s eyelashes in the same 1080p frame upscaled to 4K with Normal, FSR 1 and Sharp.</sub></p>

[Anime4K](https://github.com/bloc97/Anime4K) can sharpen lines even when the video and your screen have the same resolution.

![Saiki’s hair and the rims of his glasses look sharper with Anime4K on the right.](../../.github/assets/comparison.webp)

<p align="center"><sub>From 720p to 4K. Normal upscaling on the left, Anime4K on the right.</sub></p>

## Credits

The comparisons have no audio. Candyplay’s GPL license does not cover the footage from these series.

- [The Disastrous Life of Saiki K.](https://www.saikikusuo.com/season1/), season 1, episode 1. © 麻生周一／集英社・PK学園
- [“Ao no Sumika,” the first opening of Jujutsu Kaisen Season 2](https://jujutsukaisen.jp/news/20230707_02.php), published by TOHO animation. © Gege Akutami / Shueisha, JUJUTSU KAISEN Project.
- [The Wind Rises](https://www.ghibli.jp/works/kazetachinu/), in the 1.1.0 **What’s new** comparison. © 2013 Hayao Miyazaki/Studio Ghibli, NDHDMTK
