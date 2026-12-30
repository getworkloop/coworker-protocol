import { iso } from "./__isograph/iso";

export const assign = iso(`
  fn(id: Number, recipient: CwpParticipant) => {
    mutate_task_assign(id, recipient) {
      assignee
      manager
      status
    }
  }
`);

export const complete = iso(`
  fn(id: Number) => {
    mutate_task_complete(id) {
      assignee
      manager
      status
    }
  }
`);

export const current = iso(`
  fn(id: Number) => {
    lookup_project(id) {
      backlog {
        assignee
        status
      }
    }
  }
`);

export const task = iso(`
  fn(id: Number) => {
    lookup_task(id) {
      assignee
      manager
      status
    }
  }
`);
