def main [article: string] {
    espflash flash $"./bin/($article)" --partition-table partitions_singleapp_coredump.csv
    espflash monitor --elf ./bin/($article)
}
