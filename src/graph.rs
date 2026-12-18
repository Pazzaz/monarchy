use plotters::prelude::*;

use crate::{BucketDistribution, config::GraphConfig};

fn series_color(i: usize) -> RGBColor {
    // Palette99 is a categorical palette; pick() wraps around if i >= 99.
    let (r, g, b) = Palette99::pick(i).rgb();
    RGBColor(r, g, b)
}

pub fn save_graph(
    dists: &[(String, BucketDistribution)],
    file_name: &str,
    line: bool,
    config: GraphConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    let root = SVGBackend::new(file_name, (1000, 800)).into_drawing_area();

    root.fill(&WHITE)?;

    let mut chart = ChartBuilder::on(&root)
        .x_label_area_size(50)
        .y_label_area_size(80)
        .margin(20)
        .margin_right(40)
        .caption("Monarch", ("sans-serif", 50.0))
        .build_cartesian_2d(config.min_age..config.max_age, 0.0f64..0.03f64)?;

    chart
        .configure_mesh()
        .disable_x_mesh()
        .bold_line_style(WHITE.mix(0.3))
        .y_desc("Probability")
        .x_desc("Age")
        .axis_desc_style(("sans-serif", 30))
        .label_style(("sans-serif", 20.0)) // tick labels
        .draw()?;

    let dists_len = dists.len();

    for (dist_i, (label, dist)) in dists.iter().enumerate() {
        let bucket_size = dist.bucket_size();
        let color = series_color(dist_i);

        let buckets = dist.buckets.iter().enumerate();

        let style = color.stroke_width(4);

        let series = if line {
            let points = buckets.map(|(i, &b)| ((i as f64 + 0.5) * bucket_size, b));
            LineSeries::new(points, style)
        } else {
            let points = buckets.flat_map(|(i, &b)| {
                let x0 = i as f64 * bucket_size;
                [(x0, b), (x0 + bucket_size, b)]
            });
            LineSeries::new(points, style)
        };

        chart.draw_series(series)?.label(label.as_str()).legend(move |(x, y)| {
            PathElement::new(vec![(x, y), (x + 20, y)], color.stroke_width(2))
        });
    }

    let marker_radius = 10;
    let (top, bottom) = (0.005, 0.0008);

    let mut circles = Vec::new();

    for (dist_i, (_, dist)) in dists.iter().enumerate() {
        let color = series_color(dist_i);
        let avg = dist.average();
        let y = if dists_len > 1 {
            top - (top - bottom) * dist_i as f64 / (dists_len - 1) as f64
        } else {
            top
        };

        circles.extend([
            Circle::new((avg, y), marker_radius, color.filled()),
            Circle::new((avg, y), marker_radius, WHITE.stroke_width(1)),
            Circle::new((avg, y), marker_radius + 1, BLACK.stroke_width(1)),
        ]);
    }

    chart.draw_series(circles)?;

    chart
        .configure_series_labels()
        .background_style(WHITE.mix(0.8))
        .border_style(BLACK)
        .position(SeriesLabelPosition::UpperLeft)
        .label_font(("sans-serif", 20))
        .draw()?;

    // To avoid the IO failure being ignored silently, we manually call the
    // present function
    root.present().expect(
        "Unable to write result to file, please make sure 'plotters-doc-data' dir exists under current dir",
    );
    println!("Result has been saved to {}", file_name);

    Ok(())
}
