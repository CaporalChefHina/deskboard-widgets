import { call } from './invoke';

/** Saves an image (a `data:image/…;base64,…` URL) next to the config; returns its name. */
export function saveImage(dataUrl: string): Promise<string> {
  return call<string>('save_image', { dataUrl });
}

/** Reads a pasted or dropped file as a data URL. */
export function readAsDataUrl(file: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result));
    reader.onerror = () => reject(reader.error);
    reader.readAsDataURL(file);
  });
}
