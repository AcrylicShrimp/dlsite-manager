<script lang="ts">
  import type { WorkDownloadStatus } from "$lib/model/types";

  let {
    workId,
    downloadStatus,
    hiddenOnly = false,
    onOpenDetails,
    onToggleHidden,
    busy = false,
    left,
    top,
    onClose,
    onDownloadArchives,
    onMarkDownloaded,
    onRedownload,
    onDeleteDownload,
  }: {
    workId: string;
    downloadStatus?: WorkDownloadStatus;
    hiddenOnly?: boolean;
    onOpenDetails?: () => void;
    onToggleHidden?: () => void;
    busy?: boolean;
    left?: number;
    top?: number;
    onClose?: () => void;
    onDownloadArchives?: () => void;
    onMarkDownloaded?: () => void;
    onRedownload?: () => void;
    onDeleteDownload?: () => void;
  } = $props();

  const positioned = $derived(left !== undefined && top !== undefined);

  function placeMenu(node: HTMLElement) {
    if (left === undefined || top === undefined) return;
    const clamp = (value: number, max: number) => Math.max(6, Math.min(value, max - 6));
    node.style.left = clamp(left, window.innerWidth - node.offsetWidth) + "px";
    node.style.top = clamp(top, window.innerHeight - node.offsetHeight) + "px";
    const previous = document.activeElement;
    node.querySelector<HTMLButtonElement>("button")?.focus({ preventScroll: true });
    const dismiss = () => onClose?.();
    const outside = (event: Event) => {
      if (!node.contains(event.target as Node)) dismiss();
    };
    const keydown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        dismiss();
        if (previous instanceof HTMLElement) previous.focus({ preventScroll: true });
      } else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
        event.preventDefault();
        const items = Array.from(node.querySelectorAll<HTMLButtonElement>("button:enabled"));
        const index = items.indexOf(document.activeElement as HTMLButtonElement);
        items[(index + (event.key === "ArrowDown" ? 1 : -1) + items.length) % items.length]?.focus();
      }
    };
    const listeners = new AbortController();
    const { signal } = listeners;
    window.addEventListener("pointerdown", outside, { capture: true, signal });
    window.addEventListener("focusin", outside, { signal });
    window.addEventListener("scroll", dismiss, { capture: true, signal });
    window.addEventListener("resize", dismiss, { signal });
    window.addEventListener("blur", dismiss, { signal });
    node.addEventListener("keydown", keydown, { signal });
    return { destroy: () => listeners.abort() };
  }
</script>

<div
  class="action-menu"
  class:positioned
  role="menu"
  tabindex="-1"
  aria-label={`Actions for ${workId}`}
  use:placeMenu
>
  {#if onOpenDetails}
    <button type="button" role="menuitem" onclick={onOpenDetails}>Work details</button>
  {/if}
  {#if onToggleHidden}
    <button type="button" role="menuitem" disabled={busy} onclick={onToggleHidden}>
      {hiddenOnly ? "Unhide work" : "Hide work"}
    </button>
  {/if}
  {#if downloadStatus && downloadStatus !== "downloaded"}
    <button type="button" role="menuitem" disabled={busy} onclick={onDownloadArchives}>
      Download Archives Only
    </button>
    <button type="button" role="menuitem" disabled={busy} onclick={onMarkDownloaded}>
      Mark as Downloaded
    </button>
  {/if}
  {#if downloadStatus === "downloaded"}
    <button class="danger" type="button" role="menuitem" disabled={busy} onclick={onRedownload}>
      Re-download
    </button>
  {/if}
  {#if downloadStatus && downloadStatus !== "notDownloaded"}
    <button
      class="danger"
      type="button"
      role="menuitem"
      disabled={busy}
      onclick={onDeleteDownload}
    >
      Delete Download
    </button>
  {/if}
</div>

<style>
  .action-menu {
    display: grid;
    width: min(192px, calc(100vw - 12px));
    box-sizing: border-box;
    gap: 4px;
    padding: 6px;
    border: 1px solid var(--border-strong);
    border-radius: 8px;
    background: var(--panel-raised);
    box-shadow: 0 18px 40px rgb(0 0 0 / 38%);
  }

  .action-menu.positioned {
    position: fixed;
    z-index: 80;
  }

  button {
    justify-content: flex-start;
    width: 100%;
    min-height: 34px;
    padding: 0 10px;
    border: 0;
    color: var(--text);
    background: transparent;
    font: inherit;
    font-size: 13px;
    text-align: left;
    cursor: pointer;
  }

  button:hover:not(:disabled) {
    background: var(--panel-soft);
  }

  button:focus-visible {
    outline: none;
    background: var(--panel-soft);
    box-shadow: inset var(--focus-ring);
  }

  button.danger {
    color: var(--danger);
  }

  button.danger:hover:not(:disabled),
  button.danger:focus-visible {
    background: rgb(248 113 113 / 11%);
  }

  button:disabled {
    cursor: default;
    opacity: 0.58;
  }
</style>
