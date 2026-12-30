import { iso } from "./__isograph/iso";

export const historyPage = iso(
  `field Root.historyPage(ref: Number, before: Number) to Page`,
)(() => {
  throw Error("graph store only");
});
export const query = iso(`
  fn(ref: Number, before: Number) => {
    historyPage(ref, before) {
      room
      start
      rows
    }
  }
`);
