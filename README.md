# Wapp

WhatsApp Web en su propia ventana de macOS, sobre el WKWebView del sistema (no Chromium).

> **Estado: Bloque 1 de 4.** La ventana, la sesion, App Nap, el atajo global y los
> enlaces externos. Faltan el badge del Dock (bloque 2), las notificaciones
> nativas (bloque 3) y el modo no molestar (bloque 4).

## Requisitos

- macOS. `backgroundThrottling` necesita **macOS 14 o superior**; en versiones
  anteriores la app corre igual, pero ese ajuste no aplica.
- [Rust](https://rustup.rs) y las Command Line Tools de Xcode (`xcode-select --install`).
- Node 18+.

## Correr en desarrollo

```sh
npm install
npm run dev        # = tauri dev
```

## Compilar

```sh
npm run build      # = tauri build
```

El `.app` queda en `src-tauri/target/release/bundle/macos/Wapp.app`. Arrastralo a
`/Applications`.

### Gatekeeper

Un `.app` que compilas tu mismo **no** lleva el atributo de cuarentena — eso lo pone
la descarga desde internet — asi que lo normal es que abra sin queja.

Si alguna vez lo mueves por AirDrop o lo bajas de algun lado y macOS se niega:
**Ajustes del Sistema -> Privacidad y Seguridad -> "Abrir de todos modos"**. Desde
macOS 15 el clic derecho -> Abrir ya no sirve para saltarse esto.

Como ultimo recurso: `xattr -dr com.apple.quarantine /Applications/Wapp.app`.

## Bundle identifier

```
co.marketango.wapp
```

**No lo cambies.** De el dependen dos cosas que se pierden si cambia:

1. La ruta donde WKWebView guarda la sesion — tendrias que volver a escanear el QR.
2. El permiso de notificaciones que le diste al sistema.

## Donde vive el perfil de sesion

La sesion de WhatsApp Web (cookies, localStorage, IndexedDB) la guarda el
`WKWebsiteDataStore` por defecto, indexado por el bundle identifier:

```
~/Library/WebKit/co.marketango.wapp/
~/Library/HTTPStorages/co.marketango.wapp/
```

Borrar esas carpetas con la app cerrada equivale a cerrar sesion: al abrir de nuevo
sale el QR.

> Nota: en `npm run dev` el binario no vive dentro de un `.app`, asi que la ruta del
> data store puede no ser la misma que la del build compilado. Es posible que tengas
> que escanear el QR una vez en dev y una vez en el `.app`. Dentro de cada uno la
> sesion si debe persistir.

## Atajos globales

| Atajo | Que hace |
|---|---|
| `Cmd+Shift+W` | Trae Wapp al frente; si ya esta al frente, la esconde |
| `Cmd+Shift+M` | Alterna el silencio sin abrir la ventana *(bloque 4)* |

Se cambian en `~/Library/Application Support/co.marketango.wapp/settings.json`
sin recompilar.

> **Ojo con los atajos globales:** capturan la combinacion en **todo el sistema**.
> `Cmd+Shift+W` es "cerrar todas las ventanas" en Finder y Safari, asi que al
> registrarlo dejas de tenerlo en el resto del Mac. Si te estorba, cambialo en
> `settings.json`.
>
> Si otra app ya tiene la combinacion tomada, Wapp abre igual y lo avisa por consola
> en vez de fallar.

## Comportamiento de la ventana

- Cerrar con `Cmd+W` o el boton rojo **esconde** la ventana; el proceso sigue vivo y
  la sesion intacta. Clic en el icono del Dock la trae de vuelta.
- Para salir de verdad: `Cmd+Q`.
- Los enlaces de los chats se abren en tu navegador por defecto, no dentro de Wapp.
- `Cmd+V` para pegar imagenes y arrastrar archivos desde Finder funcionan porque el
  drop lo recibe el webview directamente.

## Fuera de alcance — v2

- Auto-update.
- Firma con Apple Developer ID / notarizacion.
- Soporte multi-cuenta.
- Preview del mensaje dentro de la notificacion cuando WhatsApp tiene la privacidad
  activada.
- **Respetar el modo Concentracion de macOS.** No hay API publica. El unico camino es
  leer `~/Library/DoNotDisturb/DB/Assertions.json`, un archivo interno sin documentar
  que Apple ha cambiado de forma entre versiones. Demasiado fragil para el beneficio.
  El interruptor manual del bloque 4 cubre el caso real.
