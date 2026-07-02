# WebLoom

WebLoom is a minimalistic, frameless HTML viewer built with Tauri v2 and Vite. It is designed to be as clean and unobtrusive as possible, utilizing native macOS visual effects (vibrancy/frosted glass) to blend seamlessly into your desktop environment.

## Features

- **Frameless & Minimalist UI:** Native macOS window with traffic lights, rounded corners, and a frosted glass background, but no visible title text or bulky frames.
- **Secure Sandboxing:** Renders HTML files safely inside an `iframe` utilizing `srcdoc` and sandboxed scripts.
- **System Integration:** Associates `.html` and `.htm` files with WebLoom so you can natively "Open with..." this app directly from Finder.
- **Keyboard Shortcuts:** Use `Cmd+O` to quickly open a new file.

## Development

### Prerequisites
- Node.js
- Rust and Cargo
- macOS (for `window-vibrancy` and macOS specific API features)

### Setup
1. Install dependencies:
   ```bash
   npm install
   ```

2. Run the development server:
   ```bash
   npm run tauri dev
   ```

### Building for Production
To build a standalone macOS `.app` bundle, run:
```bash
npm run tauri build
```
The compiled application bundle will be located at `src-tauri/target/release/bundle/macos/WebLoom.app`.

## Customizing the App Icon
To generate a new app icon for all platforms:
1. Place a high-resolution PNG image (e.g., `app-icon.png`, ideally 1024x1024) in the root directory.
2. Run the Tauri icon generator:
   ```bash
   npm run tauri icon app-icon.png
   ```

## Tech Stack
- [Tauri v2](https://v2.tauri.app)
- [Vite](https://vitejs.dev/)
- [TypeScript](https://www.typescriptlang.org/)
- `window-vibrancy` Rust crate for native macOS blur effects.
