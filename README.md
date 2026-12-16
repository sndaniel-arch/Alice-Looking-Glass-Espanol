# American McGee's Alice en español — Looking Glass (variación)

**American McGee's Alice (2000) en Android, con el launcher y los controles táctiles en español.**

> ## Créditos — léeme primero
>
> Esta es una **variación en español** de un port existente, no el port original.
>
> - **Port original para Android:** [Looking Glass Android Edition](https://github.com/Player124413/Looking-Glass-android-edition), por **Player124413 / Player1444** (Telegram: https://t.me/player1444ports). Todo el trabajo de portar el juego a Android es suyo; esta variación solo traduce, rediseña el launcher y cambia los controles táctiles sobre su trabajo.
> - **Motor Looking Glass:** [Looking Glass](https://github.com/skulitom/LookingGlass), por **skulitom** y sus contribuidores. Motor reescrito en Rust, bajo licencia MIT.
> - **Juego original:** *American McGee's Alice* (2000), de **Electronic Arts / Rogue Entertainment**. El juego, sus personajes, textos, voces, texturas, música y demás contenido pertenecen a EA y sus licenciatarios.
>
> **Este proyecto no está afiliado a EA, ni a Player1444, ni a skulitom, y no es un lanzamiento oficial.** No se reclama propiedad sobre el juego original ni sobre el port original. Los créditos y la autoría del port original se conservan intactos dentro de la app (diálogo de Créditos) y en este repositorio.
>
> La licencia MIT ([LICENSE-MIT](LICENSE-MIT)) cubre solo el código y la documentación de nueva autoría. No cubre el juego original, sus recursos ni sus marcas. Ver el aviso completo de derechos y distribución en [LEGAL.md](LEGAL.md).

## Mejoras que hicimos en esta variación

Sobre el port original de Player1444, esta variación mejora la experiencia en español y la presentación, sin romper el funcionamiento del juego:

- **Español oficial completo:** el juego funciona con los archivos oficiales en español de la edición europea (2000), con voces y subtítulos en español. No se reescribió ni se tradujo a mano ningún diálogo del juego.
- **Launcher en español y rediseñado:** todos los textos del launcher traducidos (Auto / English / Русский / **Español**), con detección automática del idioma del sistema, y una estética gótica inspirada en el primer juego. También están en español el menú de ajustes dentro del juego, el editor de controles táctiles y los avisos.
- **Controles táctiles nuevos:** medallones claros con los iconos reales del juego y anillo de bronce, botón CORRE con el Conejo Blanco, botones de arriba en español con letras limpias y legibles (MENU, MAPA, VISTA, AYUDA, PIE, GUARDAR, CARGAR) y juguetes separados abajo. Mismas funciones que los controles originales, solo cambia dónde y cómo se dibujan, y cada botón se puede mover, cambiar de tamaño u ocultar en el editor.
- **Joystick flotante:** como en los juegos de ahora, el centro del joystick nace donde cae el dedo en la parte izquierda baja de la pantalla, sigue el arrastre dentro de esa parte con más espacio para moverlo y al soltar vuelve a su lugar. No se hizo más grande: mismo tamaño, mismo reloj.
- **Cámara al derecho por defecto:** al arrastrar el dedo hacia arriba, la vista sube, siguiendo el dedo. Quien prefiera el estilo contrario puede cambiarlo en MENÚ → Controles.
- **Cartel de saltar original:** el cartelito de siempre para saltar las cinemáticas sigue ahí, con el texto limpio y la barra de progreso; se salta manteniendo la pantalla, como venía.
- **Actualizaciones de esta variación:** el botón "Actualizaciones" abre las releases de **este** repositorio, nunca las del port original (instalar la versión original perdería la traducción, los controles y el launcher en español).
- **Sin ventana de Créditos automática** al entrar y **sin botón de Telegram** en el launcher; la autoría original sigue intacta dentro de Créditos.
- **Arreglos de errores:** rondas de revisión a fondo, error por error, en el launcher, los controles, el mando físico, la importación de archivos, los guardados y las preferencias. Entre otros: los botones ya no se solapan al cambiar su tamaño, un botón viejo de mando ya no reabre pantallas, añadir paquetes de idioma o de texturas ya no invalida las partidas, y la caché de texturas ya reconoce las versiones nuevas.

El detalle de cada versión está en el [registro de cambios](CHANGELOG.md).

Mismo motor, mismos guardados y mismo paquete (`com.lookingglass.alice`): cada versión se instala encima de la anterior sin desinstalar.

## Qué NO incluye este repositorio

**No hay archivos del juego.** Este repositorio distribuye solo código (motor, launcher, herramientas) y documentación. No contiene `.pk3`, `.7z`, `.iso`, ejecutables del juego ni ningún recurso original de EA.

Necesitas tus propios archivos del juego, obtenidos legalmente. Para la ruta en español (edición europea, 2000), el launcher pide estos 6 archivos en `base/`:

| Archivo | Contenido |
|---|---|
| `pak0.pk3` | Datos principales |
| `pak1_large.pk3` | Texturas grandes (no usar `pak1_small`) |
| `pak2.pk3` | Datos |
| `pak3.pk3` | Datos |
| `pak4_spanish.pk3` | Textos y voces en español |
| `pak5_mod.pk3` | Paquete de modificación (en la edición 2000 se usa una copia de `pak5_dutch.pk3` con ese nombre) |

En el launcher, usa **"Seleccionar PK3 / ZIP"** o **"Elegir carpeta del juego"** para importarlos. Cualquier `pak4_*.pk3` cubre el hueco de idioma, incluido `pak4_spanish.pk3`; en español, el mensaje de archivos que faltan pide ese archivo por su nombre. El `pak5_mod.pk3` es opcional para iniciar: si falta, el launcher avisa pero deja jugar.

## Instalar y jugar (Android)

1. Instala el APK de esta variación encima de la versión anterior, sin desinstalar (mismo firmante y mismo paquete, los guardados y los `.pk3` se conservan).
2. Importa los 6 archivos del juego con "Seleccionar PK3 / ZIP".
3. Elige Español en el selector de idioma (o deja Auto con el sistema en español) y pulsa **INICIAR JUEGO**.

Controles táctiles: el joystick flota en la parte izquierda baja de la pantalla y arrastra en una zona vacía para girar la cámara, que por defecto sigue el dedo. En el juego, **F5/F9** son guardado/carga rápida y **Tab** abre el mapa.

## Construir desde el código

```sh
cargo test --locked
python3 tools/package_android.py --require-apk
```

El APK sale en `target/android-dist/`. Ver [Android setup and touch controls](docs/ANDROID.md) y [controles](docs/CONTROLS.md). La compilación no descarga ni incluye archivos del juego.

## Documentación

- [Instalación](docs/INSTALL.md), [Android](docs/ANDROID.md) y [controles](docs/CONTROLS.md)
- [Auditoría de campaña](docs/CAMPAIGN_RUN_AUDIT.md) y [problemas conocidos](docs/KNOWN_ISSUES.md) (del motor original)
- [Aviso de derechos y distribución](LEGAL.md)

## Licencia

Código y documentación de nueva autoría: [MIT](LICENSE-MIT). Los recursos del juego original, las grabaciones de gameplay y los componentes de terceros quedan fuera de esa licencia. **Este proyecto no está respaldado por EA ni afiliado a EA o sus licenciatarios.** EA y los titulares de derechos conservan todos los derechos sobre el juego original, sus recursos y sus marcas.
