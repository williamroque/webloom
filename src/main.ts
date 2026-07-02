import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import { readTextFile } from "@tauri-apps/plugin-fs";

let iframeEl: HTMLIFrameElement;
let containerEl: HTMLElement;

async function loadFile(filePath: string) {
    try {
        const htmlContent = await readTextFile(filePath);
        iframeEl.srcdoc = htmlContent;
        iframeEl.classList.remove("hidden");
        containerEl.classList.add("hidden");
    } catch (error) {
        console.error("Failed to read file:", error);
    }
}

async function openFilePicker() {
    const selected = await open({
        multiple: false,
        filters: [{
            name: 'HTML',
            extensions: ['html', 'htm']
        }]
    });

    if (selected && typeof selected === 'string') {
        await loadFile(selected);
    }
}

window.addEventListener("DOMContentLoaded", async () => {
    iframeEl = document.querySelector("#viewer") as HTMLIFrameElement;
    containerEl = document.querySelector("#main-container") as HTMLElement;

    const openBtn = document.querySelector("#open-btn");
    if (openBtn) {
        openBtn.addEventListener("click", openFilePicker);
    }

    window.addEventListener("keydown", (e) => {
        if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'o') {
            e.preventDefault();
            openFilePicker();
        }
    });

    const openedPath = await invoke<string | null>("get_opened_file");
    if (openedPath) {
        await loadFile(openedPath);
    }

    await listen<string>("open-file", (event) => {
        loadFile(event.payload);
    });
});
