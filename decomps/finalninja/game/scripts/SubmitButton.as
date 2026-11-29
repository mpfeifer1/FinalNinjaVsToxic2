package
{
   import com.nitrome.highscore.SubmitButton;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1995")]
   public dynamic class SubmitButton extends com.nitrome.highscore.SubmitButton
   {
      
      public function SubmitButton()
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

