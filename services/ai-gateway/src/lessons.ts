// Approved lesson content, bundled from the canonical course Markdown at
// build time. The gateway answers only for lessons and versions listed here,
// so a desktop client cannot substitute its own "lesson" text.

import lesson01 from "../../../courses/vix-and-market-risk/lessons/01-what-vix-measures.md";

export interface ApprovedLesson {
  courseId: string;
  lessonId: string;
  lessonVersion: string;
  title: string;
  /** Lesson Markdown without front matter. */
  body: string;
  /** The guided-practice question used when steering back to the lesson. */
  returnPrompt: string;
}

export class LessonParseError extends Error {}

/** Parses the flat `key: value` front matter used by the course files. */
export function parseLesson(source: string, returnPrompt: string): ApprovedLesson {
  const text = source.replace(/\r\n/g, "\n");
  if (!text.startsWith("---\n")) throw new LessonParseError("missing front matter");
  const end = text.indexOf("\n---\n", 4);
  if (end < 0) throw new LessonParseError("unterminated front matter");
  const meta = new Map<string, string>();
  for (const line of text.slice(4, end).split("\n")) {
    if (line.trim() === "") continue;
    const colon = line.indexOf(":");
    if (colon < 0) throw new LessonParseError(`malformed front-matter line: ${line}`);
    meta.set(line.slice(0, colon).trim(), line.slice(colon + 1).trim());
  }
  const body = text.slice(end + 5).replace(/^\n+/, "");
  const title = /^# (.+)$/m.exec(body)?.[1]?.trim();
  const get = (key: string): string => {
    const value = meta.get(key);
    if (!value) throw new LessonParseError(`front matter is missing ${key}`);
    return value;
  };
  if (!title) throw new LessonParseError("lesson has no title heading");
  return {
    courseId: get("course_id"),
    lessonId: get("lesson_id"),
    lessonVersion: get("lesson_version"),
    title,
    body,
    returnPrompt,
  };
}

const LESSONS: readonly ApprovedLesson[] = [
  parseLesson(
    lesson01,
    "What does the VIX move from 19 to 23 add to your understanding of this hypothetical session, and what would be an overreach?",
  ),
];

export function approvedLessons(): readonly ApprovedLesson[] {
  return LESSONS;
}

export function findLesson(courseId: string, lessonId: string, lessonVersion: string): ApprovedLesson | undefined {
  return LESSONS.find(
    (l) => l.courseId === courseId && l.lessonId === lessonId && l.lessonVersion === lessonVersion,
  );
}
