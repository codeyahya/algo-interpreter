# Performance

A2D queues CPU geometry and batches adjacent compatible render state while preserving call order. It reuses/grows a GPU vertex buffer; textures and text surfaces use caches. Avoid excessive state changes when order permits, reuse loaded resources, and keep text surfaces within sensible sizes. Physics uses bounded fixed substeps; particle systems have a maximum capacity of 50,000 each. These are implementation details, not a promise of a particular frame rate: GPU, window scale, asset sizes and host vary. Profile the actual target before changing architecture.
