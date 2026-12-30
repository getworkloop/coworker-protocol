import { iso } from "./__isograph/iso";

export const query = iso(`
  fn(id: Number) => {
    lookup_project(id) {
      name
      backlog {
        summary
        status
      }
    }
  }
`);
