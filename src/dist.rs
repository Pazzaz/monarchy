pub fn average_dist(dists: &[BucketDistribution]) -> BucketDistribution {
    // Crashes here, for unwrapping a None value
    let bucket_size = dists.first().unwrap().bucket_size;

    let mut out = BucketDistribution::new(bucket_size);
    for dist in dists {
        assert_eq!(dist.bucket_size, bucket_size);
        out.expand_to_buckets(dist.buckets.len());
        for (i, v) in dist.buckets.iter().enumerate() {
            out.buckets[i] += v;
        }
    }

    for v in &mut out.buckets {
        *v /= dists.len() as f64;
    }
    out
}

pub struct BucketDistribution {
    bucket_size: f64,
    pub buckets: Vec<f64>,
}

impl BucketDistribution {
    pub fn new(bucket_size: f64) -> Self {
        Self { buckets: Vec::new(), bucket_size }
    }

    pub fn bucket_size(&self) -> f64 {
        self.bucket_size
    }

    pub fn expand_to_buckets(&mut self, n: usize) {
        if self.buckets.len() < n {
            self.buckets.resize_with(n, || 0.0);
        }
    }

    pub fn average(&self) -> f64 {
        let mut total = 0.0;
        let mut avg_bot = 0.0;
        let mut avg_top = 0.0;
        for (i, bucket) in self.buckets.iter().enumerate() {
            avg_bot += i as f64 * self.bucket_size * bucket;
            avg_top += (i + 1) as f64 * self.bucket_size * bucket;
            total += bucket;
        }
        (avg_bot + avg_top) / (2.0 * total)
    }
}
