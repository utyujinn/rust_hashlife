struct sparse_int_matrix{
  pub v: Vec<i8>,
  pub col_index: Vec<i32>,
  pub compressed_row_index: Vec<i32>,
}

// smatに値を設定
impl sparse_int_matrix{
  pub fn new(){
    Self {
      v: vec![],
      col_index: vec[],
      compressed_row_index: vec[],
    }
  }

  fn set_smat(&self, y: i32, x: i32){
    

  }

  fn set_smat(&mut self, vals: Vec<Vec<i32>>){
    let mut idx=0;
    let d = vals.len();
    for i in 0..d{
      for j in 0..d{
        if vals[i][j]!=0{
          self.v[idx]=vals[i][j];
          self.col_index[idx]=j;
          idx++;
        }
      }
    }
    self.compressed_row_index[i+1]=idx;
  }

  fn 
}

// smatの中身をprind_dmatと同じように表示
void print_smat(SparseIntMat *smat) {
  printf("[");
  for(int i=0;i<D;i++){
    if(i!=0)printf(" ");
    int cnt=0;
    for(int j=smat->compressed_row_index[i];j<smat->compressed_row_index[i+1];j++){
      while(cnt<smat->col_index[j]){
        printf("0, ");
        cnt++;
      }
      printf("%d, ", smat->v[j]);
      cnt++;
    }
    while(cnt<D){
      printf("0, ");
      cnt++;
    }
    if (i!=D-1) {
      printf("\n");
    }
  }
  printf("]\n");
}

// y = A @ x を計算
void mul_smat_dvec(const SparseIntMat *A, const DenseIntVec *x, DenseIntVec *y) {
  for(int i=0;i<D;i++){
    y->elems[i]=0;
    for(int j=A->compressed_row_index[i];j<A->compressed_row_index[i+1];j++){
      y->elems[i]+=A->v[j]*x->elems[A->col_index[j]];
    }
  }
}

int main(int argc, char *argv[]) {
    SparseIntMat A2;  // 疎な正方行列。引数で指定したものが入る
    set_smat(&A2, vals_smat);
    print_smat(&A2);

    // y = A2 @ x  を計算。@は行列積。
    mul_smat_dvec(&A2, &x, &y);
    print_dvec(&y);


    return 0;
}
