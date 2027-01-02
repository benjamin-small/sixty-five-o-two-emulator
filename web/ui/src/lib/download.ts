/** Have the browser save something as a file. */
export function download(contents: Blob, name: string): void {
  const link = document.createElement("a");
  link.href = URL.createObjectURL(contents);
  link.download = name;
  link.click();
  // Not at once, as some browsers only begin to read it after this.
  setTimeout(() => URL.revokeObjectURL(link.href), 60_000);
}
