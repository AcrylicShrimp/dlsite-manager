import type { Meta, StoryObj } from "@storybook/sveltekit";
import ButtonStory from "./harnesses/ButtonStory.svelte";

const meta = {
  title: "Foundations/Button",
  component: ButtonStory,
  tags: ["autodocs"],
  args: {
    label: "Sync library",
    variant: "primary",
    tone: "normal",
    disabled: false,
  },
  argTypes: {
    variant: { control: "select", options: ["primary", "secondary", "text"] },
    tone: { control: "select", options: ["normal", "muted", "error"] },
  },
} satisfies Meta<typeof ButtonStory>;

export default meta;
type Story = StoryObj<typeof meta>;

export const Primary: Story = {};

export const Secondary: Story = {
  args: { label: "Reload", variant: "secondary" },
};

export const Danger: Story = {
  args: { label: "Delete local files", variant: "secondary", tone: "error" },
};

export const Text: Story = {
  args: { label: "Copy ID", variant: "text" },
};

export const Disabled: Story = {
  args: { label: "Downloading", disabled: true },
};
