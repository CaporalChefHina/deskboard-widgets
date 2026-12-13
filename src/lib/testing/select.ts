import { fireEvent, screen } from '@testing-library/svelte';

/** Opens a `Select` (bits-ui) by its trigger and picks the option named `name`. */
export async function chooseOption(trigger: HTMLElement, name: string): Promise<void> {
  await fireEvent.pointerDown(trigger, { button: 0, pointerType: 'mouse' });
  const option = await screen.findByRole('option', { name });
  await fireEvent.pointerUp(option, { button: 0, pointerType: 'mouse' });
  await fireEvent.click(option);
}
