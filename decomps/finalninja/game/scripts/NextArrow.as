package
{
   import com.nitrome.highscore.ArrowButton;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1984")]
   public dynamic class NextArrow extends ArrowButton
   {
      
      public function NextArrow()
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

