const [year, day] = process.argv.slice(2);
if (!year || !day) {
  console.error("Usage: node get-example.mjs <year> <day>");
  process.exit(1);
}

const url = `https://adventofcode.com/${year}/day/${day}`;
const res = await fetch(url);
if (!res.ok) {
  console.error(`Error fetching example: ${res.status} from ${url}`);
  process.exit(1);
}

const match = (await res.text()).match(/<pre><code>([\s\S]*?)<\/code><\/pre>/);
if (!match) {
  console.error(`Error fetching example: no example found at ${url}`);
  process.exit(1);
}

// strip inline tags like <em>, then decode entities
const example = match[1]
  .replace(/<[^>]+>/g, "")
  .replace(/&lt;/g, "<")
  .replace(/&gt;/g, ">")
  .replace(/&quot;/g, '"')
  .replace(/&#39;/g, "'")
  .replace(/&amp;/g, "&");

console.log(example.trim());
