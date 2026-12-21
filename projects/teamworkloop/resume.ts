// One instance per authenticated member per host process. A cursor denotes
// the boundary immediately before the next frame, including at eviction.
export class ReplayWindow {
  private frames: { before: string; line: string }[] = [];
  private size = 0;
  cursor: string = crypto.randomUUID();

  append(line: string) {
    this.frames.push({ before: this.cursor, line });
    this.cursor = crypto.randomUUID();
    this.size += line.length;
    while (this.frames.length > 256 || this.size > 1024 * 1024) {
      this.size -= this.frames.shift()!.line.length;
    }
  }

  since(cursor: string) {
    if (cursor === this.cursor) return [];
    const i = this.frames.findIndex((frame) => frame.before === cursor);
    return i < 0 ? null : this.frames.slice(i).map((frame) => frame.line);
  }
}
