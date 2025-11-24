pub Struct Book{
    pub title:String,
    pub author:String,
};

impl Book {
   pub fn new(title:String, author:String) -> Book{
     Book {
        title,
        author
     }
   }
}