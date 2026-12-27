<?php

/**
 * IDE stubs for the datastat extension. Do not include this file at runtime.
 */

namespace DataStat;

class Exception extends \Exception {}

final class Dataset
{
    /**
     * Loads a CSV file. pandas: pandas.read_csv()
     *
     * @param array{
     *     delimiter?: string,
     *     decimal?: '.'|',',
     *     header?: bool,
     *     quoting?: bool,
     *     encoding?: 'utf-8'|'windows-1252',
     *     columns?: list<string|int>,
     *     maxRows?: int,
     *     maxGroups?: int
     * } $options
     * @throws Exception
     */
    public static function fromCsv(string $path, array $options = []): Dataset {}

    /** pandas: len(df) */
    public function rowCount(): int {}

    /**
     * Loaded column names. pandas: df.columns.tolist()
     *
     * @return list<string>
     */
    public function columns(): array {}

    /**
     * pandas: df[column].describe()
     *
     * @return array{count: int, missing: int, mean: ?float, std: ?float, min: ?float,
     *               q1: ?float, median: ?float, q3: ?float, max: ?float}
     * @throws Exception
     */
    public function describe(string $column): array {}

    /**
     * pandas: df.groupby(key)[value].agg(['count', 'sum', 'mean', 'min', 'max'])
     *
     * @return array<int|string, array{count: int, sum: float, mean: ?float, min: ?float, max: ?float}>
     * @throws Exception
     */
    public function groupBy(string $key, string $value): array {}

    /**
     * Pearson correlation. pandas: df[x].corr(df[y])
     *
     * @throws Exception
     */
    public function correlation(string $x, string $y): ?float {}

    /**
     * Least squares line. numpy: numpy.polyfit(x, y, 1)
     *
     * @return array{slope: ?float, intercept: ?float, r2: ?float}
     * @throws Exception
     */
    public function linearRegression(string $x, string $y): array {}
}
