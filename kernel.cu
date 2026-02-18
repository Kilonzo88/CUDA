// kernel.cu
extern "C" __global__  // ← Add "extern C" for Rust
void add(int n, float *x, float *y)
{
  int index = threadIdx.x;
  int stride = blockDim.x;
  for (int i = index; i < n; i += stride)
      y[i] += x[i];
}