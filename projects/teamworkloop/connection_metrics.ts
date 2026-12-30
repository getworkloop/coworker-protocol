// One object per TLS socket. Never retain the invitation, cursor or raw report.
export class ConnectionMetrics {
  queueMs = 0;
  authMs = 0;
  dispatched = 0;
  catalogMs = 0;
  replayMode = "full";
  roomsCount = 0;
  messagesReplayed = 0;
  offered = false;
  reported = false;
  ready?: ReturnType<ConnectionMetrics["snapshot"]>;

  snapshot(historyMs: number, revision: string | undefined) {
    return {
      hostBuildSha: revision && /^[0-9a-f]{40}$/.test(revision)
        ? revision
        : undefined,
      replayMode: this.replayMode,
      roomsCount: this.roomsCount,
      messagesReplayed: this.messagesReplayed,
      queueMs: this.queueMs,
      authMs: this.authMs,
      catalogMs: this.catalogMs,
      replayMs: Math.max(0, historyMs - this.catalogMs),
    };
  }

  report(line: string) {
    if (!this.offered || this.reported || !this.ready || line.length > 128) {
      return;
    }
    const m =
      /^desktop-interactive-v1 (\d{1,8}(?:\.\d{1,8}){1,3}|-) ([a-f0-9]{40}|-) (canary|alpha|beta|delta|stable|production|local|-) (\d{1,7})$/
        .exec(line);
    if (!m || Number(m[4]) > 3600000) return;
    this.reported = true;
    return {
      event: "desktop_interactive",
      ...this.ready,
      historyMs: this.ready.catalogMs + this.ready.replayMs,
      desktopVersion: m[1] === "-" ? undefined : m[1],
      desktopBuildSha: m[2] === "-" ? undefined : m[2],
      desktopChannel: m[3] === "-" ? undefined : m[3],
      interactiveMs: Number(m[4]),
    };
  }
}
