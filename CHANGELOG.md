# Registro de cambios — American McGee's Alice en español

Variación en español del port Looking Glass para Android. Cada versión se
instala encima de la anterior, con la misma firma, sin desinstalar y sin
perder las partidas ni los archivos del juego.

Las versiones .14 a .19 son versiones de prueba.
La .21 es la versión candidata al primer release.

## v0.32.0.27 — 13 de diciembre de 2026 (versionCode 3314)

- El joystick ahora es flotante, como en los juegos de ahora: el
  centro nace donde cae el dedo en la parte izquierda baja de la
  pantalla (el cuarto inferior izquierdo), sigue el arrastre dentro
  de esa parte y al soltar vuelve a su lugar de siempre. No se hizo
  más grande: mismo tamaño, mismo reloj, más espacio para moverlo
  (el dedo viaja una vez y media el radio antes de llegar a la
  velocidad máxima).
- Menos tirones: la foto para la miniatura del guardado ya no se
  toma cada 5 segundos en pleno juego (eso entrecortaba un frame),
  sino cada 30, y al guardar se sigue tomando al momento.
- Al brincar entre zonas, una superficie ya no se corta de golpe:
  la visibilidad une lo que se ve desde el ojo y desde un poco
  arriba y abajo, el recorrido del brinco.
- Añadir el pack HD o cambiar el pack de idioma ya no invalida las
  partidas guardadas, y las texturas HD ya se ven aunque hubiera
  caché de antes (la caché ahora sabe qué versión de cada textura
  guardó).
- La caché de texturas en memoria ya tiene techo y suelta lo viejo
  entre niveles, en vez de retenerlo todo para siempre.
- Al importar, el tope de tamaño del ZIP se respeta mientras se
  escribe y el .pk3 suelto también tiene tope.
- Un sonido que no cabía en la caché ya no se vuelve a leer y
  decodificar cada vez que suena.

## v0.32.0.26 — 11 de diciembre de 2026 (versionCode 3313)

- Los medallones ya no se solapan en tabletas ni en plegables: en
  pantallas más estrechas que 16:9 (16:10, 4:3, plegable) se achican lo
  justo para no cruzarse, y en 16:9 no cambia nada.

## v0.32.0.25 — 11 de diciembre de 2026 (versionCode 3312)

- Los 17 errores que encontró la verificación final de la .24, ya
  arreglados uno por uno, sin tocar nada de lo que ya funcionaba.
- Con el tamaño de botones al máximo (All Size), los medallones ya no
  crecen sin freno ni se solapan entre ellos.
- Un botón Back o Start viejo, guardado de antes, ya no reabre el
  inventario o el mapa al cerrar otra pantalla.
- El cartel de saltar la escena ya sale también en las cinemáticas de
  school2, donde antes no aparecía.
- Las acciones de mando que no tienen botón asignado ya se explican en
  el editor, y ahí se ven con un guión en vez de quedarse en blanco.
- Al importar un ZIP, el tope de tamaño ya se respeta mientras se
  escribe, no solo al final: un ZIP demasiado grande no deja un archivo
  a medias.
- El estado del editor táctil ya se ve en pantalla: antes existía pero
  no se dibujaba nunca.
- El cartel de saltar ya no se dibuja encima del menú ni de la pausa.
- El cartel de saltar ya tiene su texto también en ruso.
- La palabra "Archivo" ya se traduce en los avisos, y los errores que
  vienen de Java ya salen en español en vez de en inglés crudo.
- Si hay archivos .pk3 sueltos, el ZIP ya avisa que se salta en vez de
  callarse.
- El estado de las actualizaciones ya no vuelve atrás después de
  importar: el "listo" se recalcula al terminar, y el estado del
  launcher ya cabe entero en 6 líneas sin perder avisos.
- El subtítulo del launcher ya se mide con el texto en su idioma, para
  que no se corte ni se desborde.
- "Restablecer" ya llega también a los ajustes de Video, Audio y
  Juego, no solo a Controles.
- Si el archivo de preferencias se corrompe, ya se recupera lo que se
  puede entrada por entrada, en vez de perderlo todo.
- Cuando el mando se desconecta y el juego se pausa, el sprint ya no
  se queda bloqueado al volver.

## v0.32.0.24 — 10 de diciembre de 2026 (versionCode 3311)

- El cartel de saltar la escena vuelve: el usuario aclaró que solo se
  quitaba la píldora verde "MANTEN PARA SALTAR", y que el cartel
  cafecito original ("Manten la pantalla para saltar la escena") se
  deja. Vuelve a la intro y a las cinemáticas del juego, en su sitio
  de siempre (arriba, debajo del medidor de jefe), con su barra de
  progreso blanca.
- El texto del cartel ya no sale roto ni solapado: la causa era la
  fuente Asrafel a 18 px, que a ese tamaño se deshace y su sombra la
  duplicaba. Ahora el texto va en Verdana limpia, como las plaquitas
  de arriba, y el cartel se escala con la pantalla para que el texto
  quepa entero dentro, sin cortarse.
- La píldora verde "MANTEN PARA SALTAR" sigue sin aparecer en juego
  (solo en el editor, para moverla u ocultarla). Saltar sigue siendo
  solo aplastar la pantalla y mantener el dedo 0,65 segundos.
- Los controles D2 no cambian: medallones con anillo de bronce y
  CORRE oscuro, como en la .23.

## v0.32.0.23 — 10 de diciembre de 2026 (versionCode 3310)

- Ya no hay botón de saltar la animación: se quitó la píldora "MANTEN
  PARA SALTAR" de la intro y de las cinemáticas del juego, y también el
  cartel del centro, que salía con el texto roto y solapado.
- Saltar vuelve a ser como venía originalmente: solo aplastar la
  pantalla y mantener el dedo 0,65 segundos salta la intro y las
  cinemáticas. Sin botón y sin cartel.
- Los botones bajos son la Variante D2, elegida por el usuario: los
  medallones son más claros, con un sol radial suave detrás del dibujo
  y un anillo de bronce, sin líneas blancas. Los dibujos reales del
  juego se ven más grandes y claros.
- El botón CORRE es ahora un medallón violeta oscuro, sin nada blanco:
  el Conejo Blanco va teñido de lavanda claro sobre el violeta oscuro
  y la palabra "CORRE" también va en lavanda, para que se lea bien.
  Las plaquitas de arriba no cambian.

## v0.32.0.22 — 10 de diciembre de 2026 (versionCode 3309)

- Los controles ya se ven bonitos y modernos de verdad: los medallones
  redondos tienen el disco oscuro casi sólido y un anillo plateado
  grueso y nítido, sin aspecto borroso ni gastado, y los dibujos reales
  del juego se ven más grandes y claros dentro del círculo.
- El joystick ya no tiene el halo violeta borroso: un solo anillo
  plateado grueso y el reloj dorado bien visible.
- El botón CORRE ya se ve bien: el Conejo Blanco lleva una moneda clara
  detrás (era tinta negra sobre fondo oscuro y no se veía) y la palabra
  "CORRE" va en letra limpia, no en la fuente gastada.
- La película inicial ya se puede saltar de dos formas, como las
  cinemáticas del juego: con el botón "MANTEN PARA SALTAR", que ahora
  sí se ve arriba a la derecha durante la intro, o manteniendo un dedo
  quieto en cualquier zona vacía de la pantalla. El joystick y los
  botones no la saltan por accidente, y un arrastre de cámara tampoco.

## v0.32.0.21 — 9 de diciembre de 2026 (versionCode 3308)

Segunda caza sobre la .20: no salió ningún error grave nuevo.

- El cartel de saltar la escena ya no tapa los subtítulos de la intro de
  la Duquesa: ahora va arriba, debajo del medidor de jefe.
- Los avisos de importación (por ejemplo, un archivo duplicado) ya se ven
  en el lanzador también en el explorador de carpetas, no solo al importar
  desde Android.
- La pantalla de pausa ya dice en español cómo continuar el juego.
- El botón Back del mando ya no se puede asignar a una acción (ya actúa
  como Escape en los menús); si se intenta, el juego avisa que está
  reservado.
- La pausa con la tecla P ya no deja CORRE activado al volver.
- Los gatillos L2/R2 ya no bajan de 255 a mitad de pulsación.
- La etiqueta de la tecla Enter ya dice REINTENTAR, no SALTAR.
- Los mensajes de eventos del juego y los objetos recogidos en la escuela
  ya están en español.

## v0.32.0.19 — 9 de diciembre de 2026 (versionCode 3306)

- Las letras de los botones de arriba ya se ven limpias: ahora usan la
  fuente Verdana, en blanco puro con sombra, en el mismo tamaño y lugar.
- La línea de estado ya dice "Buscando nuevas actualizaciones..." (de uso
  general, no "nuestras") y vuelve sola a "Datos del juego listos" a los
  ~2 segundos, ya no se queda atascada.
- La cámara táctil ya va al derecho por defecto: al mover para arriba, la
  vista sube; al bajar, baja. El ajuste "Invert Touch Look" sigue en
  MENÚ > Controles por si alguien lo quiere al revés.

## v0.32.0.18 — 9 de diciembre de 2026 (versionCode 3305)

- El menú de ajustes dentro del juego ya está en español. La resolución y
  la pantalla completa ya no salen en Android, porque no hacían nada ahí.
- El editor para mover botones ya está en español, con 19 elementos,
  incluido el de saltar cinemática, y el botón MENÚ ya no se puede ocultar.
- Las frases del juego en español: "MANTEN PARA SALTAR",
  "TOCA PARA REINTENTAR", "CERRAR JUGUETES", la ayuda y los juguetes.
- El mensaje de archivos que faltan ya pide el `pak4_spanish.pk3`.
- El cartel de saltar la cinemática ya no tapa el botón CARGAR.
- En pantallas 16:9 los botones de la derecha ya no se solapan al tacto.
- El ajuste "All Size" ya agranda de verdad los botones, el joystick y
  el texto.
- Los créditos ya empiezan en español, con la autoría intacta.
- El botón de "Actualizaciones" ya lleva el enlace a nuestro propio
  repositorio.

## v0.32.0.17 — 9 de diciembre de 2026 (versionCode 3304)

- Los botones de arriba quedan con el mismo tamaño, solo nítidos: fondo,
  borde y texto totalmente opacos, sin borroso.
- La ventana de actualizaciones ya no es la del port original: no sale la
  "Four", ni Telegram, ni el GitHub original. Ahora dice
  "Nuestras actualizaciones", con la versión instalada de esta variación.

## v0.32.0.16 — 9 de diciembre de 2026 (versionCode 3303)

- Los 7 botones de arriba en español y bien visibles: MENU, MAPA, VISTA,
  AYUDA, PIE, GUARDAR y CARGAR (sin acento en MENU, porque la fuente del
  juego no tiene la É en mayúscula).
- Cada botón verificado uno por uno: hace la acción que debe hacer.

## v0.32.0.15 — 9 de diciembre de 2026 (versionCode 3302)

- Controles táctiles nuevos, con el acomodo elegido por el usuario
  (Idea F): joystick grande con el reloj, 6 botones redondos a la derecha
  con los dibujos reales del juego, botón CORRE con el Conejo Blanco y los
  3 juguetes abajo en el centro. Los controles viejos ya no salen.
- Cada botón hace su función, sin cambiar cómo juega.

## v0.32.0.14 — 8 de diciembre de 2026 (versionCode 3301)

- Primera versión de prueba de la variación.
- Launcher en español: título "American McGee's Alice", estado del juego,
  idioma Español, FPS, gráficos y controles, sin botón de Telegram arriba
  y sin la ventana de Créditos automática al entrar.
- Icono nuevo con la portada del juego.
- El juego funciona con los archivos oficiales en español de los discos
  europeos.

## v0.32.0.20 — 9 de diciembre de 2026 (versionCode 3307)

Ronda pre-release: se arreglan los errores que encontró la verificación a
fondo antes del primer release.

- Si se desconecta el mando, ya no se queda ningún botón pegado.
- La lista de Controles, la pantalla de muerte, el inventario, los
  capítulos, la dificultad y los avisos del juego ya están en español.
- Si el archivo de ajustes se corrompe, ya no se pierde todo: se guarda
  un respaldo y se conserva lo que sí sirve.
- Saltar una cinemática ya solo pasa con el botón de saltar o tocando el
  centro de la pantalla, no por apoyar el pulgar en el joystick.
- Los gatillos LT/RT ya no parpadean.
- La fila de "Editar HUD / Configuración del mando" ya no se solapa con
  el botón INICIAR.
- Los mensajes de error de ZIP ya caben completos.
- La importación ya avisa si el nombre del archivo viene cambiado
  (por ejemplo, "pak0 (1).pk3") en vez de decir que se importó bien y
  luego decir que falta.
- La píldora de saltar escena del editor ya se respeta en el juego.
- "REINTENTAR" ya se lee bien en pantallas chicas y con el tamaño al
  mínimo.
- El panel del editor ya no tapa el botón USAR.
- El botón Back del mando ya tiene función por defecto.
- La cámara ya no se salta de más al mantener START.
- "Restablecer" ya resetea todo lo de su pestaña.
- Los ajustes de ratón ya no salen en Android, donde no hay ratón.
- El estado de "Buscando nuevas actualizaciones..." ya dura 2 segundos
  de verdad, no 120 imágenes.
- Abrir Actualizaciones desde Créditos ya no deja dos ventanas apiladas.
- La píldora "TOCA PARA REINTENTAR" ya no tapa el panel de muerte en
  pantallas bajas.
- El cartel de saltar la escena ya no tapa los juguetes.
- Las etiquetas de la ayuda ya dicen USAR, SALTAR, AGACHARSE, CORRE,
  GATO, PIE, JUGUETES, MAPA y AYUDA en vez de los nombres en inglés.
- CORRE ya no se queda activado al abrir el menú o al morir.
- Las orillas de los botones ya se ven modernas: borde plateado, liso y
  sólido, sin aspecto gastado. Los iconos de dentro no cambian.
- El botón Back del mando ya funciona como B para cerrar menús, y el texto
  que lo explicaba ya dice claro que "Atrás" es el botón de Android.
- La app ya no pide el permiso de internet, porque no usa la red para
  nada.
- El juego ya arranca sin el `pak5_mod.pk3` (las texturas HD son
  opcionales); si falta, avisa que va con las texturas normales.
- Las películas del juego ya no se saltan por apoyar el pulgar en el
  joystick.
