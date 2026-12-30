import { iso } from "./__isograph/iso";

// Only the graph store implements this field.
export const threadSource = iso(`field Root.threadSource(ref: Number) to Source`)(() => {
  throw Error("server field");
});

export const query = iso(`
  fn(ref: Number) => {
    threadSource(ref) {
      id
      parent
      author
      text
      reply
      files
    }
  }
`);
