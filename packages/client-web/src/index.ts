export interface ViewportConfig {
  mode: 'UMAM' | 'SMM' | 'OPSM' | 'OSSM' | 'OGSM' | 'LMM' | 'CREATIVE_OFFLINE';
  rmiasinSchema: '0300';
  webgpuPreferred: boolean;
}

export const DEFAULT_VIEWPORT_CONFIG: ViewportConfig = {
  mode: 'UMAM',
  rmiasinSchema: '0300',
  webgpuPreferred: true,
};
