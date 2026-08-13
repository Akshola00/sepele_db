pub struct Table {
    pub name: String,
    pub fields: HashMap<String, DataType>,
    pub columns: HashMap<String, Vec<DataType>>,
    pub select_columns: Vec<String>,
}

impl Table {
    pub fn save(
        &self,
        mode: SaveMode,
        format: FileFormat
    ) -> Result<(), TableErrors> {
        todo!()
    }

    pub fn load(
        table_name: String,
        select_columns: Vec<String>,
        format: FileFormat,
    ) -> Result<Table, TableErrors> {
        todo!()
    }
}
