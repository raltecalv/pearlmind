export interface PhiLabDimensions {
  compactCubeMeters: [number, number, number];
  expandedRoomMeters: [number, number, number];
  nominalPressureAtm: number;
}

export const PHI_WORKBENCH_SPEC: PhiLabDimensions = {
  compactCubeMeters: [0.08, 0.08, 0.08],
  expandedRoomMeters: [12, 8, 3.4],
  nominalPressureAtm: 1.0,
};
