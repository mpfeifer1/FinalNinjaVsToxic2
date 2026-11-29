package
{
   import com.nitrome.highscore.ArrowButton;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1987")]
   public dynamic class PrevArrow extends ArrowButton
   {
      
      public function PrevArrow()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

