"use client";

import { StepStack, type Step } from "@/components/ui/step-stack";

const settings = {
  tint: "#176B5B",
  curl: 110,
  bounce: 0.5,
};

/* The demo's Google Fonts. In a Next.js app, use next/font/google instead. */
if (typeof document !== "undefined" && !document.getElementById("step-stack-fonts")) {
  const style = document.createElement("style");
  style.id = "step-stack-fonts";
  style.textContent = "@import url('https://fonts.googleapis.com/css2?family=Host+Grotesk:wght@300..800&display=swap'); .rh-host-grotesk { font-family: 'Host Grotesk', sans-serif; }";
  document.head.appendChild(style);
}

const sans = { className: "rh-host-grotesk", style: { fontFamily: "'Host Grotesk', sans-serif" } };

const ITEMS = [
  { title: "Understand", line: "Aligning on your business goals, audience, and project direction." },
  { title: "Plan", line: "Mapping out page structure, milestones, and clear delivery timelines." },
  { title: "Create", line: "Designing clean layouts and building responsive interfaces." },
  { title: "Review", line: "Testing across screen sizes and refining every detail with your feedback." },
  { title: "Deliver", line: "Handing over production code, files, and assets ready to launch." },
];

const STEPS: Step[] = ITEMS.map((s, i) => ({
  label: `Step ${i + 1} of ${ITEMS.length}: ${s.title}. ${s.line}`,
  content: (
    <div className="h-full w-full bg-[var(--step-bg,#FAF9F6)] text-[var(--step-ink,#202522)] [container-type:size]">
      <div className="flex h-full flex-col px-[8cqw] pt-[11cqw] pb-[8cqw]">
        <span className="text-[30cqw] leading-[0.78] font-light tracking-[-0.07em] text-[var(--step-accent,#176B5B)]">
          {String(i + 1).padStart(2, "0")}
        </span>
        <span className="mt-auto text-[9cqw] leading-[1.02] font-medium tracking-[-0.035em]">{s.title}</span>
        <span className="mt-[2.5cqw] text-[4.6cqw] leading-[1.35] text-[var(--step-mute,#595F5B)]">{s.line}</span>
        <span className="mt-[7cqw] flex gap-[1.6cqw]">
          {ITEMS.map((_, j) => (
            <span
              key={j}
              className="h-[1.1cqw] flex-1 rounded-full"
              style={{
                background: j <= i ? "var(--step-accent, #176B5B)" : "var(--step-track, rgba(32,37,34,0.12))",
              }}
            />
          ))}
        </span>
      </div>
    </div>
  ),
}));

function DemoContent(props: Partial<typeof settings> = {}) {
  const v = { ...settings, ...props };

  return (
    <main className={`${sans.className} bg-[#FAF9F6] text-white`}>
      <StepStack
        steps={STEPS}
        marquee="How It Works"
        tint={String(v.tint)}
        curl={Number(v.curl)}
        bounce={Number(v.bounce)}
        marqueeClassName="text-[clamp(5rem,13vw,13rem)] leading-none font-light tracking-[-0.045em] text-white/90"
      >
        <div className="absolute inset-0 bg-[#202522]" />
        <div className="absolute inset-x-[-20%] bottom-0 h-[70svh] bg-[radial-gradient(50%_60%_at_50%_100%,rgba(23,107,91,0.45),rgba(23,107,91,0.12)_50%,transparent_80%)]" />
      </StepStack>
      <section className="flex min-h-[50svh] items-center justify-center px-5 text-center text-[#202522]">
        <p className="text-[clamp(2rem,4vw,2.75rem)] leading-[1.09] font-medium tracking-[-0.025em]">
          Five Steps. <span className="text-[#595F5B]">Then We Build.</span>
        </p>
      </section>
    </main>
  );
}

/** The demo in its own colours, filling the frame. */
export default function StepStackDemo(props: Partial<typeof settings> = {}) {
  return (
    <div className="min-h-svh w-full" style={{ background: "#202522" }}>
      <DemoContent {...props} />
    </div>
  );
}
