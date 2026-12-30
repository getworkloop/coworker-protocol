import { iso } from "./__isograph/iso";

export const sidebar = iso(
  `field Root.sidebar to Sidebar`,
)(() => {
  throw Error("graph store only");
});
export const query = iso(`
  fn() => {
    sidebar {
      capabilities
      conversations
      historyIndex
    }
  }
`);
