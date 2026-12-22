import React from "react";
import { Composition } from "remotion";
import { FPS, HowTo, SAMPLE, howToMetadata } from "./HowTo";
import { DURATION, Turnkey } from "./Turnkey";

export const Root: React.FC = () => (
  <>
    <Composition id="Turnkey" component={Turnkey} durationInFrames={DURATION} fps={30} width={1280} height={720} />
    {/* A how-to's steps (`--props=how-to.json`, from Cloud Admin › Content): its length follows them. */}
    <Composition
      id="HowTo"
      component={HowTo}
      defaultProps={SAMPLE}
      calculateMetadata={howToMetadata}
      durationInFrames={FPS * 10}
      fps={FPS}
      width={1280}
      height={720}
    />
  </>
);
