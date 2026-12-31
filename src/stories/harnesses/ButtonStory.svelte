<script lang="ts">
  import Button from "#lib/components/workspace/Button.svelte";

  let {
    label = "Continue",
    variant = "primary",
    tone = "normal",
    disabled = false,
  }: {
    label?: string;
    variant?: "primary" | "secondary" | "text";
    tone?: "normal" | "muted" | "error";
    disabled?: boolean;
  } = $props();
</script>

<Button {variant} {tone} {disabled}>{label}</Button>
