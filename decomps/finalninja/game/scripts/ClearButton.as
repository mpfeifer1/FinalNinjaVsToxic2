package
{
   import com.nitrome.highscore.ClearButton;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1998")]
   public dynamic class ClearButton extends com.nitrome.highscore.ClearButton
   {
      
      public function ClearButton()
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

