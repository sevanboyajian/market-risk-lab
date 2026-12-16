import ReactMarkdown from "react-markdown";
import remarkGfm from "remark-gfm";
import remarkMath from "remark-math";
import rehypeKatex from "rehype-katex";

/**
 * The lessons write display math as \[ ... \]; remark-math expects $$ ... $$.
 * This converts delimiters for display only; the canonical Markdown is unchanged.
 */
export function normalizeMath(source: string): string {
  return source.replace(/\\\[([\s\S]*?)\\\]/g, (_m, expr: string) => `$$\n${expr.trim()}\n$$`);
}

export function Markdown({ source }: { source: string }) {
  return (
    <ReactMarkdown remarkPlugins={[remarkGfm, remarkMath]} rehypePlugins={[rehypeKatex]}>
      {normalizeMath(source)}
    </ReactMarkdown>
  );
}
