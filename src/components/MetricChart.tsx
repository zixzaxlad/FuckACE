import {
  CartesianGrid,
  Line,
  LineChart,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from 'recharts';
import { useTheme } from '@mui/material/styles';
import type { PerfDataPoint } from '../types/app';

export type MetricKey = Exclude<keyof PerfDataPoint, 'time'>;

export interface MetricLine {
  dataKey: MetricKey;
  name: string;
  stroke: string;
}

interface MetricChartProps {
  title: string;
  data: PerfDataPoint[];
  unit: string;
  height?: number;
  tooltipFormatter: (value: unknown) => string;
  lines: readonly MetricLine[];
}

export function MetricChart({
  title,
  data,
  unit,
  height = 104,
  tooltipFormatter,
  lines,
}: MetricChartProps) {
  const theme = useTheme();
  const isDark = theme.palette.mode === 'dark';

  const gridStroke = isDark ? 'rgba(244, 242, 236, 0.07)' : 'rgba(28, 26, 22, 0.08)';
  const axisTickColor = isDark ? '#6f6c64' : '#8c887e';
  const tooltipBg = isDark ? '#1b1b19' : '#fcfbf9';
  const tooltipBorder = isDark ? 'rgba(244, 242, 236, 0.16)' : 'rgba(28, 26, 22, 0.16)';
  const tooltipText = isDark ? '#f2f0ea' : '#1a1917';

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
      <span className="fa-sec-label">{title}</span>
      <ResponsiveContainer width="100%" height={height}>
        <LineChart data={data} margin={{ top: 4, right: 10, left: -16, bottom: 0 }}>
          <CartesianGrid strokeDasharray="2 3" stroke={gridStroke} vertical={false} />
          <XAxis
            dataKey="time"
            tick={{ fontSize: 10, fill: axisTickColor }}
            axisLine={{ stroke: gridStroke }}
            tickLine={false}
            interval="preserveStartEnd"
          />
          <YAxis
            tick={{ fontSize: 10, fill: axisTickColor }}
            axisLine={false}
            tickLine={false}
            domain={[0, 'auto']}
            unit={unit}
          />
          <Tooltip
            contentStyle={{
              backgroundColor: tooltipBg,
              border: `1px solid ${tooltipBorder}`,
              borderRadius: 7,
              fontSize: 11,
              color: tooltipText,
              boxShadow: 'none',
            }}
            itemStyle={{ padding: '1px 0' }}
            labelStyle={{ color: axisTickColor, marginBottom: 4 }}
            formatter={(value: unknown) => [tooltipFormatter(value)]}
          />
          {lines.map((line) => (
            <Line
              key={line.dataKey}
              type="monotone"
              dataKey={line.dataKey}
              name={line.name}
              stroke={line.stroke}
              dot={false}
              strokeWidth={1.6}
              connectNulls
              isAnimationActive={false}
            />
          ))}
        </LineChart>
      </ResponsiveContainer>
    </div>
  );
}
