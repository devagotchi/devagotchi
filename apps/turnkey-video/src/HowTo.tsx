import React from "react";
import { AbsoluteFill, type CalculateMetadataFunction, Series, useCurrentFrame } from "remotion";
import { Caption, Mark, Scene, appear } from "./kit";
import { c, font } from "./theme";

/** A how-to's steps as the hub gives them (`content_video_props`, Cloud Admin › Content › Guides,
 * "Download the steps"): the site's product for the title card, the how-to's title and
 * description, each step's words without markup, and how long each step stays on screen. */
export type HowToProps = {
  brand: string;
  title: string;
  description: string;
  steps: { title: string; text: string }[];
  seconds_per_step: number;
  file: string;
};

export const FPS = 30;
const TITLE = 90;
const CLOSING = 75;

/** A how-to with no steps given yet: the composition still opens in the studio. */
export const SAMPLE: HowToProps = {
  brand: "Your product",
  title: "A how-to",
  description: "Download a how-to's steps from Cloud Admin and render them.",
  steps: [
    { title: "The first step", text: "What to do first." },
    { title: "The next step", text: "What to do next." },
  ],
  seconds_per_step: 6,
  file: "out/how-to.mp4",
};

const stepFrames = (props: HowToProps) => Math.max(2, Math.round(props.seconds_per_step)) * FPS;

/** The video's length follows its steps (Remotion's calculateMetadata): a title card, each step,
 * then a closing card. */
export const howToMetadata: CalculateMetadataFunction<HowToProps> = ({ props }) => ({
  durationInFrames: TITLE + props.steps.length * stepFrames(props) + CLOSING,
  fps: FPS,
});

const Card: React.FC<{ dur: number; brand: string; heading: string; line: string }> = ({ dur, brand, heading, line }) => {
  const f = useCurrentFrame();
  const a = appear(f, 4, 16);
  return (
    <Scene dur={dur} bg={c.deep}>
      <div style={{ position: "absolute", left: 120, right: 120, top: 200, color: c.onDeep }}>
        <div style={{ display: "flex", alignItems: "center", gap: 16, font: `700 30px/1 ${font.ui}`, opacity: a }}>
          <Mark size={56} bg={c.onDeep} egg={c.deep} face={c.onDeep} />
          {brand}
        </div>
        <div style={{ marginTop: 34, font: `700 60px/1.06 ${font.display}`, letterSpacing: "-0.02em", opacity: appear(f, 14, 16) }}>{heading}</div>
        <div style={{ marginTop: 24, color: c.onDeepMuted, font: `26px/1.4 ${font.ui}`, opacity: appear(f, 26, 16) }}>{line}</div>
      </div>
    </Scene>
  );
};

const StepScene: React.FC<{ dur: number; n: number; of: number; title: string; text: string }> = ({ dur, n, of, title, text }) => {
  const f = useCurrentFrame();
  const a = appear(f, 6, 16);
  return (
    <Scene dur={dur}>
      <div style={{ position: "absolute", left: 120, right: 120, top: 150 }}>
        <div style={{ color: c.muted, font: `600 22px/1 ${font.ui}`, opacity: a }}>{`${n} / ${of}`}</div>
        <div style={{ marginTop: 22, color: c.text, font: `700 54px/1.1 ${font.display}`, letterSpacing: "-0.02em", opacity: a,
          transform: `translateY(${(1 - a) * 14}px)` }}>{title}</div>
        <div style={{ marginTop: 28, maxWidth: 960, color: c.text, font: `30px/1.45 ${font.ui}`, opacity: appear(f, 18, 18) }}>{text}</div>
      </div>
      <Caption n={n} text={title} at={10} />
    </Scene>
  );
};

/** A how-to, step by step: the composition a guide's video is rendered from (`render-how-to.sh`). */
export const HowTo: React.FC<HowToProps> = (props) => {
  const each = stepFrames(props);
  return (
    <AbsoluteFill style={{ background: c.bg }}>
      <Series>
        <Series.Sequence durationInFrames={TITLE}>
          <Card dur={TITLE} brand={props.brand} heading={props.title} line={props.description} />
        </Series.Sequence>
        {props.steps.map((step, i) => (
          <Series.Sequence key={i} durationInFrames={each}>
            <StepScene dur={each} n={i + 1} of={props.steps.length} title={step.title} text={step.text} />
          </Series.Sequence>
        ))}
        <Series.Sequence durationInFrames={CLOSING}>
          <Card dur={CLOSING} brand={props.brand} heading={props.title} line={`${props.steps.length} steps`} />
        </Series.Sequence>
      </Series>
    </AbsoluteFill>
  );
};
