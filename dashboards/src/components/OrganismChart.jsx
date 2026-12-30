
import { useEffect, useRef } from 'react';
import { animate } from 'animejs';

import {
  BarChart,
  Bar,
  CartesianGrid,
  XAxis,
  YAxis,
  Tooltip,
  ResponsiveContainer,
  Cell,
} from 'recharts';

function renderBarTooltip({ active, payload, label }) {
  if (!active || !payload || payload.length === 0) {
    return null;
  }

  const genomeCount = payload[0].value;

  return (
    <div
      style={{
        backgroundColor: '#ffffff',
        border: '1px solid #d0d7de',
        borderRadius: '6px',
        padding: '0.5rem 0.75rem',
        boxShadow: '0 4px 12px rgba(0, 0, 0, 0.08)',
        color: '#1f2328',
      }}
    >
      <div style={{ fontSize: '0.85rem', marginBottom: '0.25rem' }}>
        Window size: <strong>{label}</strong>
      </div>

      <div
        style={{
          display: 'flex',
          alignItems: 'baseline',
          gap: '0.4rem',
          fontSize: '0.85rem',
        }}
      >
        <span>Constituent genomes:</span>
        <span style={{ fontSize: '1.15rem', fontWeight: 700 }}>
          {genomeCount}
        </span>
      </div>
    </div>
  );
}

function OrganismChart({
  organism,
  results,
  selectedWindowSize,
  onSelectWindowSize,
  chartHeight = 160,
}) {
  const panelRef = useRef(null);

  function handleBarClick(data) {
    if (data && data.payload) {
      onSelectWindowSize(data.payload.window_size);
    }
  }

  useEffect(() => {
    if (!panelRef.current) return;

    animate(panelRef.current, {
      opacity: [0, 1],
      translateY: [12, 0],
      duration: 350,
      ease: 'outQuad',
    });
  }, [organism]);

  return (
    <article
      ref={panelRef}
      style={{
        display: 'flex',
        flexDirection: 'column',
        minHeight: 0,
      }}
    >
      <div
        style={{
          display: 'flex',
          alignItems: 'baseline',
          justifyContent: 'space-between',
          gap: '0.75rem',
          marginBottom: '0.35rem',
        }}
      >
        <h3
          style={{
            fontSize: '1.15rem',
            margin: 0,
            fontWeight: 600,
          }}
        >
          {organism}
        </h3>

        {selectedWindowSize !== null && (
          <span style={{ fontSize: '0.85rem', color: '#475569' }}>
            Window: <strong>{selectedWindowSize}</strong>
          </span>
        )}
      </div>

      <ResponsiveContainer width="100%" height={chartHeight}>
        <BarChart
          data={results}
          margin={{ top: 8, right: 16, bottom: 14, left: 12 }}
        >
          <CartesianGrid strokeDasharray="3 3" />

          <XAxis
            dataKey="window_size"
            label={{
              value: 'Window size',
              position: 'insideBottom',
              offset: -8,
            }}
          />

          <YAxis
            allowDecimals={false}
            label={{
              value: 'Genomes',
              angle: -90,
              position: 'insideLeft',
              offset: 4,
              style: { textAnchor: 'middle' },
            }}
          />

          <Tooltip content={renderBarTooltip} />

          <Bar
            dataKey="number_of_genomes"
            cursor="pointer"
            onClick={handleBarClick}
          >
            {results.map((result) => (
              <Cell
                key={result.window_size}
                fill={
                  result.window_size === selectedWindowSize
                    ? '#482173'
                    : '#299D83'
                }
              />
            ))}
          </Bar>
        </BarChart>
      </ResponsiveContainer>
    </article>
  );
}

export default OrganismChart;
