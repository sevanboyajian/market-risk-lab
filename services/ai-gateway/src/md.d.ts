// Lesson Markdown is bundled as text (see the [[rules]] entry in wrangler.toml).
declare module "*.md" {
  const text: string;
  export default text;
}
