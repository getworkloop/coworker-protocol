// Authenticated Fetch supplies the session binding header EventSource lacks.
export async function consume(
  response: Response,
  deliver: (value: unknown) => void,
) {
  if (!response.ok || !response.body) throw Error("View unavailable");
  let buffer = "";
  for await (
    const chunk of response.body.pipeThrough(new TextDecoderStream())
  ) {
    buffer += chunk;
    let split;
    while ((split = /\r?\n\r?\n/.exec(buffer))) {
      const data = buffer.slice(0, split.index).split(/\r?\n/).filter((line) =>
        line.startsWith("data:")
      ).map((line) => line.slice(5)).join("\n");
      buffer = buffer.slice(split.index + split[0].length);
      if (data) deliver(JSON.parse(data));
    }
  }
}
