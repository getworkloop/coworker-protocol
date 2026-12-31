import { chromium } from "npm:playwright@1.60.0";
const browser = await chromium.launch();
try {
  const page = await browser.newPage();
  page.setDefaultTimeout(110000);
  page.on("pageerror", (e) => console.error(e.message.slice(0, 150)));
  await page.goto(Deno.args[0]);
  const input = page.locator("textarea");
  await input.waitFor();
  if (Deno.args[1] === "vertex") {
    await page.getByText(/Gemini on Google Vertex AI/).waitFor();
  }
  const main = page.locator("main");
  for (
    const [i, q] of [
      "My new project is named Maple Lantern. Just repeat its name back to me.",
      "What was the project name I just gave you?",
      "What are two ways to test this project with friends?",
    ].entries()
  ) {
    const now = Date.now();
    await input.fill(q);
    await input.press("Enter");
    const reply = page.getByText("Your coworker", { exact: true }).nth(i);
    await reply.or(
      page.getByText(
        /Message saved.*(unavailable|run out|couldn’t reply|busy)/,
      ),
    ).first().waitFor();
    const result = (await main.innerText()).split("Your coworker").at(-1)!
      .split("Message your coworker")[0].trim();
    console.log(i + 1, Date.now() - now, result.slice(-250));
    if (!await reply.isVisible() || i === 1 && !/maple lantern/i.test(result)) {
      throw Error("check failed");
    }
  }
} finally {
  await browser.close();
}
