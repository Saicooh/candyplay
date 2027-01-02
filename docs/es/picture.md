# Modo Fluido y escalado

[Volver al README](../../README.es.md) &emsp; [English](../en/picture.md)

## Encontrar los ajustes adecuados

Pulsa **Probar** junto a **Recomendar ajustes de imagen** en **Ajustes → Imagen y rendimiento**. En unos 30 segundos, Candyplay comprueba qué aguanta tu tarjeta gráfica y te recomienda un modo de imagen y un escalador. Tú decides si los usas.

## Modo Fluido

En **Ajustes → Imagen y rendimiento** puedes elegir el modo de imagen y activar el contador de FPS. En el reproductor, el contador indica si estás usando Original, mpv o Lossless Scaling.

Pulsa `I` para alternar entre Original y Fluido. Con `R` puedes repetir los últimos diez segundos en el otro modo para ver la diferencia.

[Lossless Scaling](https://store.steampowered.com/app/993090/) es opcional. Si lo instalaste desde Steam, Candyplay lo usa automáticamente cuando es compatible.

https://github.com/user-attachments/assets/f86d2777-1b68-4663-94ae-0b2b24102a77

<p align="center"><sub>A velocidad normal, 24 fps a la izquierda y 120 fps a la derecha con Lossless Scaling. Para ver los 120 fps necesitas una pantalla configurada a 120 Hz o más.</sub></p>

![Al acercarse la cámara a Gojo, las líneas del suelo avanzan a saltos a la izquierda y con más fluidez a la derecha.](../../.github/assets/motion.webp)

<p align="center"><sub>A media velocidad se aprecia mejor la diferencia entre 24 fps (izquierda) y 96 fps (derecha).</sub></p>

## Escalado

Abre **Más opciones → Imagen y rendimiento → Escalado** mientras ves un episodio. Al ampliar un vídeo de 720p, **Definido** recupera las líneas finas y **Nítido** las marca más. Ambos usan [ArtCNN](https://github.com/Artoriuz/ArtCNN). FSR 1, NVIDIA Image Scaling y SGSR son más ligeros y no dependen de la marca de tu tarjeta gráfica.

![El detalle del ojo de Gojo alterna entre el escalado normal, FSR 1 y ArtCNN.](../../.github/assets/upscaling.webp)

<p align="center"><sub>Fíjate en las pestañas de Gojo al pasar de 1080p a 4K con Normal, FSR 1 y Nítido.</sub></p>

[Anime4K](https://github.com/bloc97/Anime4K) puede afinar los trazos incluso cuando el vídeo y la pantalla tienen la misma resolución.

![El pelo y la montura de las gafas de Saiki se ven más definidos con Anime4K, a la derecha.](../../.github/assets/comparison.webp)

<p align="center"><sub>De 720p a 4K. Escalado normal a la izquierda y Anime4K a la derecha.</sub></p>

## Créditos

Las comparaciones no tienen audio. La GPL de Candyplay no cubre las imágenes de estas series.

- [Saiki Kusuo no Ψ-nan](https://www.saikikusuo.com/season1/), temporada 1, episodio 1. © 麻生周一／集英社・PK学園
- [«Ao no Sumika», primer opening de la segunda temporada de Jujutsu Kaisen](https://jujutsukaisen.jp/news/20230707_02.php), publicado por TOHO animation. © Gege Akutami / Shueisha, JUJUTSU KAISEN Project.
- [El viento se levanta](https://www.ghibli.jp/works/kazetachinu/), en la comparación de **Novedades** de la 1.1.0. © 2013 Hayao Miyazaki/Studio Ghibli, NDHDMTK
