import { useEffect, useState } from 'react';
import { getOrganismFilename } from '../data/organismFiles';
import {
  BarChart,
  Bar,
  CartesianGrid,
  XAxis,
  YAxis,
  Tooltip,
  ResponsiveContainer,
} from 'recharts';


function CountUp({ value }) {
  const safeValue = Number(value) || 0;
  const [displayValue, setDisplayValue] = useState(safeValue);

  useEffect(() => {
    const duration = 700;
    let animationFrame;
    let startTime;

    function updateCount(timestamp) {
      if (startTime === undefined) {
        startTime = timestamp;
      }

      const progress = Math.min(
        (timestamp - startTime) / duration,
        1
      );

      const easedProgress = 1 - Math.pow(1 - progress, 3);

      setDisplayValue(
        Math.round(safeValue * easedProgress)
      );

      if (progress < 1) {
        animationFrame = requestAnimationFrame(updateCount);
      }
    }

    animationFrame = requestAnimationFrame(updateCount);

    return () => {
      cancelAnimationFrame(animationFrame);
    };
  }, [safeValue]);

  return <>{displayValue.toLocaleString()}</>;
}


function GeneDistribution({ organism, windowSize }) {
  const [organismData, setOrganismData] = useState(null);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState(null);

  useEffect(() => {
    async function loadOrganismData() {
      try {
        setIsLoading(true);
        setError(null);

        const filename = getOrganismFilename(organism);

        if (!filename) {
          throw new Error(`No data file registered for ${organism}`);
        }

        const response = await fetch(
          `${import.meta.env.BASE_URL}/data/experiment-03/distributions/${filename}.json`
        );

        if (!response.ok) {
        throw new Error(`Could not load ${filename}.json`);
        }

        const data = await response.json();
        setOrganismData(data);
      } catch (err) {
        setError(err.message);
      } finally {
        setIsLoading(false);
      }
    }

    loadOrganismData();
  }, [organism]);

  if (isLoading) {
    return <p>Loading gene distribution...</p>;
  }

  if (error) {
    return <p>Error: {error}</p>;
  }

  const result = organismData?.results?.find(
    (item) => item.window_size === windowSize
  );

  if (!result) {
    return <p>No results for this window size.</p>;
  }

  const values = Array.isArray(result.genes_per_genome)
    ? result.genes_per_genome
    : [];

  let bins = [];
  if (values.length > 0) {
    const numberOfBins = Math.min(10, values.length);
    const minValue = Math.min(...values);
    const maxValue = Math.max(...values);

    const binWidth = Math.max(
      1,
      Math.ceil((maxValue - minValue + 1) / numberOfBins)
    );

    bins = Array.from({ length: numberOfBins }, (_, index) => {
      const start = minValue + index * binWidth;
      const end = start + binWidth - 1;

      return {
        range: `${start}–${end}`,
        count: 0,
      };
    });

    values.forEach((value) => {
      const binIndex = Math.min(
        Math.floor((value - minValue) / binWidth),
        numberOfBins - 1
      );

      bins[binIndex].count += 1;
    });
  }

  return (
    <section className="distribution-layout">
      <div
        className="genome-composition"
        style={{
          display: 'flex',
          flexDirection: 'column',
          gap: '0.9rem',
          padding: '1rem',
          borderRadius: '8px',
          backgroundColor: 'rgba(72, 33, 115, 0.08)',
        }}
      >
        <h4 style={{ margin: 0, fontSize: '1.05rem' }}>Peeled Pangenome Composition</h4>

        <div
          className="composition-stat"
          style={{ display: 'flex', flexDirection: 'column', gap: '0.15rem' }}
        >
          <span
            className="stat-value core-value"
            style={{ fontSize: '2rem', fontWeight: 700, lineHeight: 1.1 }}
          >
            <CountUp value={result.core_size} />
          </span>
          <span className="stat-label" style={{ fontSize: '0.9rem' }}>
            Core gene(s)
          </span>
        </div>

        <div
          className="composition-stat"
          style={{ display: 'flex', flexDirection: 'column', gap: '0.15rem' }}
        >
          <span
            className="stat-value shell-value"
            style={{ fontSize: '2rem', fontWeight: 700, lineHeight: 1.1 }}
          >
            <CountUp value={result.shell_size} />
          </span>
          <span className="stat-label" style={{ fontSize: '0.9rem' }}>
            Shell gene(s)
          </span>
        </div>

        <p style={{ margin: '0.25rem 0 0', fontSize: '0.9rem' }}>
          Number of constituent genomes: <strong>{result.number_of_genomes}</strong>
        </p>
      </div>

      <div className="gene-distribution" style={{ minWidth: 0 }}>
        <h4 style={{ marginTop: 0, marginBottom: '0.75rem', fontSize: '1.05rem' }}>
          Gene distribution — window size {windowSize}
        </h4>

        <ResponsiveContainer width="100%" height={300}>
          <BarChart
            data={bins}
            margin={{ top: 10, right: 20, bottom: 16, left: 24 }}
          >
            <CartesianGrid strokeDasharray="3 3" />

            <XAxis
              dataKey="range"
              label={{
                value: 'Range of genes per genome',
                position: 'insideBottom',
                offset: -8,
              }}
            />

            <YAxis
              allowDecimals={false}
              label={{
                value: 'Number of genomes',
                angle: -90,
                position: 'insideLeft',
                offset: -6,
                style: { textAnchor: 'middle' },
              }}
            />

            <Tooltip />

            <Bar dataKey="count" fill="#482173" />
          </BarChart>
        </ResponsiveContainer>
      </div>
    </section>
  );
}

export default GeneDistribution;