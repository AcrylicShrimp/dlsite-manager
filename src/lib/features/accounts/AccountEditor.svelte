<script lang="ts">
  import Button from "$lib/components/workspace/Button.svelte";
  import Field from "$lib/components/ui/Field.svelte";
  import TextInput from "$lib/components/ui/TextInput.svelte";
  import FormActions from "$lib/components/workspace/FormActions.svelte";

  let {
    editing = false,
    saving = false,
    label = $bindable(""),
    onSave,
  }: {
    editing?: boolean;
    saving?: boolean;
    label?: string;
    onSave: (event: SubmitEvent) => void;
  } = $props();
</script>

<form onsubmit={onSave} class="dm:flex dm:flex-col dm:gap-4">
  <Field id="account-label" label="Account name"
    ><TextInput
      id="account-label"
      autocomplete="off"
      disabled={saving}
      bind:value={label}
    /></Field
  >
  {#if !editing}
    <p class="dm:m-0 dm:text-sm dm:text-draft-dim" role="status">
      {saving
        ? "Complete sign-in in the DLsite window. Close that window to cancel."
        : "Choose a name for this account. Sign in on DLsite to save a session on this device."}
    </p>
  {/if}
  <FormActions>
    <Button variant="primary" type="submit" disabled={saving || !label.trim()}
      >{editing ? (saving ? "Saving…" : "Save account") : (saving ? "Waiting for sign-in…" : "Sign in with DLsite")}</Button
    >
  </FormActions>
</form>
